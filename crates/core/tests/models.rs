//! Calls the methods of each model as `oracle/record_models.php` did in PHP,
//! and compares the results.

use std::fs;
use std::path::PathBuf;
use std::sync::Once;

use php_class::construct;
use php_class::prelude::*;
use php2rs_compatibility_tools::intl;
use php2rs_compatibility_tools::value::object::GenericObject;
use php2rs_compatibility_tools::value::{Key, date_create};
use rstest::rstest;
use serde_json::{Value as Json, json};

/// The objects, in the order in which they are seen.
#[derive(Default)]
struct Replay {
    known: Vec<Value>,
}

impl Replay {
    fn id(&mut self, object: &Value) -> usize {
        let found = self.known.iter().position(|known| same(known, object));
        found.unwrap_or_else(|| {
            self.known.push(object.clone());
            self.known.len() - 1
        })
    }

    /// The value that the recorder made.
    fn make(&mut self, json: &Json) -> Outcome {
        let Some(object) = json.as_object() else {
            return Ok(match json {
                Json::Bool(value) => Value::from(*value),
                Json::Number(value) => Value::from(value.as_i64().unwrap()),
                Json::String(value) => Value::from(value.as_str()),
                _ => Value::Null,
            });
        };
        if let Some(text) = object.get("float") {
            return Ok(text.as_str().unwrap().parse::<f64>().unwrap().into());
        }
        if let Some(pairs) = object.get("array") {
            let mut array = PhpArray::new();
            for pair in pairs.as_array().unwrap() {
                let key = self.make(&pair[0])?;
                array.insert(Key::from_value(&key).unwrap(), self.make(&pair[1])?);
            }
            return Ok(array.into());
        }
        if let Some(text) = object.get("date") {
            return construct(
                object["class"].as_str().unwrap(),
                &[&Value::from(text.as_str().unwrap())],
            );
        }
        if let Some(text) = object.get("interval") {
            return construct("DateInterval", &[&Value::from(text.as_str().unwrap())]);
        }
        if object.contains_key("collection") {
            return Ok(collection::empty());
        }
        if let Some(id) = object.get("object") {
            return Ok(self.known[usize::try_from(id.as_u64().unwrap()).unwrap()].clone());
        }
        if object["new"] == "SplFileInfo" {
            let file = Value::new_object(GenericObject::new("SplFileInfo", PhpArray::new()));
            self.id(&file);
            return Ok(file);
        }
        let args = self.arguments(&object["args"])?;
        let made = construct(
            object["new"].as_str().unwrap(),
            &args.iter().collect::<Vec<_>>(),
        )?;
        self.id(&made);
        Ok(made)
    }

    fn arguments(&mut self, json: &Json) -> Outcome<Vec<Value>> {
        let list = json.as_array().unwrap();
        list.iter().map(|argument| self.make(argument)).collect()
    }

    /// The value as the recorder writes it.
    fn write(&mut self, value: &Value) -> Json {
        match value {
            Value::Null => Json::Null,
            Value::Bool(value) => json!(value),
            Value::Int(value) => json!(value),
            Value::Float(number) => json!({ "float": format!("{number:?}") }),
            Value::String(text) => json!(text.to_string_lossy()),
            Value::Array(array) => json!({ "array": self.pairs(&array.clone().into()) }),
            Value::Object(object) => {
                if value.is_a("DateTimeInterface") {
                    let format = |format: &str| {
                        let text = value.call("format", &[&Value::from(format)]);
                        text.unwrap().text().unwrap()
                    };
                    let now = date_create::date_create(b"now", None).unwrap().unwrap();
                    let seconds: i64 = format("U").parse().unwrap();
                    let now: i64 = now.format("U").parse().unwrap();
                    let text = if (seconds - now).abs() < 86400 {
                        "now".to_owned()
                    } else {
                        format("Y-m-d H:i:s")
                    };
                    return json!({ "date": text, "class": object.class() });
                }
                if value.is_a(r"Doctrine\Common\Collections\Collection") {
                    let array = value.call("toArray", &[]).unwrap();
                    return json!({ "collection": self.pairs(&array) });
                }
                json!({ "class": object.class(), "id": self.id(value) })
            }
            other @ Value::Resource(_) => json!(format!("{other:?}")),
        }
    }

    fn pairs(&mut self, array: &Value) -> Vec<Json> {
        let pairs = array.pairs().unwrap();
        pairs
            .iter()
            .map(|(key, value)| json!([self.write(key), self.write(value)]))
            .collect()
    }

    /// Does one recorded call, and gives the step with the result of Rust.
    fn step(&mut self, object: &Value, step: &Json) -> Json {
        let method = step["call"].as_str().unwrap();
        let result = self
            .arguments(&step["args"])
            .and_then(|args| object.call(method, &args.iter().collect::<Vec<_>>()));
        let mut done = json!({ "call": method, "args": step["args"] });
        if step["closure"] == true {
            return step.clone();
        }
        match result {
            Ok(text) if method == "getHash" => {
                done["gives"] = Json::Null;
                done["length"] = json!(text.text().unwrap().len());
            }
            Ok(value) => done["gives"] = self.write(&value),
            Err(thrown) => {
                done["throws"] = json!([thrown.class, message(&thrown)]);
            }
        }
        done
    }
}

/// The message, without the folder of the recorded application or of Rust.
fn message(thrown: &Thrown) -> String {
    let text = thrown.message.to_string_lossy();
    match (
        text.split_once(" in \""),
        text.split_once("/Resources/data/"),
    ) {
        (Some((start, _)), Some((_, end))) => format!("{start} in \"{end}"),
        _ => text.into_owned(),
    }
}

fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        shop_core::declare();
        currency::declare();
        inventory::declare();
        locale::declare();
        shop_payum_bundle::declare();
    });
    intl::Locale::set_default("en");
}

#[rstest]
fn methods_give_what_php_gives(#[files("tests/recorded/*/*.json")] path: PathBuf) {
    declare();
    let recorded: Json = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let mut replay = Replay::default();
    let object = replay.make(&recorded["start"]).unwrap();
    let steps = recorded["steps"].as_array().unwrap();
    let different = steps.iter().find_map(|step| {
        Some((step, replay.step(&object, step))).filter(|(php, rust)| *php != rust)
    });
    assert!(
        different.is_none(),
        "{}",
        different.map_or_else(String::new, |(php, rust)| format!(
            "PHP:  {php}\nRust: {rust}"
        ))
    );
}
