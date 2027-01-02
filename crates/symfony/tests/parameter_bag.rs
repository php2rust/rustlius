//! An application's own class that extends `ParameterBag`, compared with PHP
//! (`oracle/record_parameter_bag.php`).
//!
//! Upstream: none

#![expect(clippy::unwrap_used, reason = "a panic is a test failure")]

use php_class::prelude::*;
use rstest::rstest;
use serde_json::Value as Json;

const SHOP: &str = "ShopBag";
const PARENT: &str = r"Symfony\Component\HttpFoundation\ParameterBag";

/// The bag of the recorder.
fn bag() -> Outcome {
    symfony_objects::declare();
    Class::new(SHOP)
        .extends(PARENT)
        .method(
            "get(string $key, mixed $default = null): mixed",
            |this, args| {
                let value = this.call_of(PARENT, "get", &[&args[0]])?;
                Ok(if value.is_null() {
                    args[1].clone()
                } else {
                    value
                })
            },
        )
        .register();
    let parameters = php_array!["page" => "12", "none" => Value::Null, "list" => php_array![1, 2], "yes" => "on"];
    let bag = construct(SHOP, &[&parameters.into()])?;
    bag.call("add", &[&Value::from(php_array!["word" => "ab-1"])])?;
    bag.call("set", &[&"last".into(), &3.into()])?;
    bag.call("remove", &[&"last".into()])?;
    Ok(bag)
}

fn given(method: &str, arguments: &Json) -> Json {
    let arguments: Vec<Value> = arguments
        .as_array()
        .unwrap()
        .iter()
        .map(|argument| argument.as_str().unwrap().into())
        .collect();
    let arguments: Vec<&Value> = arguments.iter().collect();
    let given = bag().and_then(|bag| bag.call(method, &arguments));
    match given.and_then(|value| php::json_encode(&[&value])) {
        Ok(text) => serde_json::from_str(&text.text().unwrap()).unwrap(),
        Err(error) => format!("{}: {}", error.class, error.message.to_string_lossy()).into(),
    }
}

#[rstest]
fn an_own_bag_gives_the_same_as_in_php(
    #[values(
        "get",
        "get_null",
        "get_missing",
        "has",
        "has_missing",
        "all",
        "all_key",
        "all_text",
        "keys",
        "getInt",
        "getInt_wrong",
        "getString",
        "getBoolean",
        "getAlpha",
        "getDigits",
        "count"
    )]
    name: &str,
) {
    let recorded: Json = serde_json::from_str(include_str!("recorded/parameter_bag.json")).unwrap();
    let method = name.split('_').next().unwrap();
    assert_eq!(
        given(method, &recorded[name]["arguments"]),
        recorded[name]["gives"]
    );
}
