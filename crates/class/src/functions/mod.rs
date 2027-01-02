//! More functions of PHP, in the form of the module `php`.
//!
//! Upstream: none

#![expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]

mod arrays;
mod callables;
mod files;
mod sorting;
mod text;

use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

pub use arrays::*;
pub use callables::*;
pub use files::*;
use php2rs_compatibility_tools::hash::{Output, hash};
use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::filter::{self, FilterError};
use php2rs_compatibility_tools::value::object::is_instance;
use php2rs_compatibility_tools::value::serialize::{Classes, Unserializer, try_serialize};
use php2rs_compatibility_tools::value::{
    Key, PhpArray, Thrown, Value, error_handler, functions, ops,
};
use php2rs_doctrine_persistence::php_reflection;
pub use sorting::*;
use symfony_type_info::class_table;
pub use text::*;

use crate::{Outcome, Php, loose, same, unserialize};

static NULL: Value = Value::Null;

fn argument<'a>(arguments: &[&'a Value], index: usize) -> &'a Value {
    arguments.get(index).copied().unwrap_or(&NULL)
}

/// The array at `index`; another value is an empty one.
fn array(arguments: &[&Value], index: usize) -> PhpArray {
    match argument(arguments, index) {
        Value::Array(array) => array.clone(),
        _ => PhpArray::new(),
    }
}

fn length(number: usize) -> Value {
    i64::try_from(number).unwrap_or(i64::MAX).into()
}

/// `is_array()`.
pub fn is_array(arguments: &[&Value]) -> Outcome {
    Ok(matches!(argument(arguments, 0), Value::Array(_)).into())
}

/// `class_exists()`.
pub fn class_exists(arguments: &[&Value]) -> Outcome {
    let class = argument(arguments, 0).text()?;
    let class = class.trim_start_matches('\\');
    Ok((php_reflection::class_info(class).is_some() || class_table::exists(class)).into())
}

/// `get_class()`.
pub fn get_class(arguments: &[&Value]) -> Outcome {
    Ok(argument(arguments, 0)
        .as_object()
        .map_or(Value::Null, |object| object.class().into()))
}

/// `get_debug_type()`.
pub fn get_debug_type(arguments: &[&Value]) -> Outcome {
    Ok(Value::from(argument(arguments, 0).debug_type().as_str()))
}

/// `is_a($object, $class, $allow_string)`.
pub fn is_a(arguments: &[&Value]) -> Outcome {
    let class = argument(arguments, 1).text()?;
    Ok(match argument(arguments, 0) {
        Value::Object(object) => is_instance(&**object, &class),
        Value::String(name) if argument(arguments, 2).is_truthy() => {
            php_reflection::is_a(&name.to_string_lossy(), &class)
        }
        _ => false,
    }
    .into())
}

/// `is_subclass_of()`.
pub fn is_subclass_of(arguments: &[&Value]) -> Outcome {
    let name = match argument(arguments, 0) {
        Value::Object(object) => object.class().to_owned(),
        value => value.text()?,
    };
    let class = argument(arguments, 1).text()?;
    let same = name.eq_ignore_ascii_case(&class);
    Ok((!same && php_reflection::is_a(&name, &class)).into())
}

/// `filter_var($value, $filter, $options)`.
pub fn filter_var(arguments: &[&Value]) -> Outcome {
    let filter = ops::to_int(argument(arguments, 1));
    filter::filter_var(argument(arguments, 0), filter, argument(arguments, 2)).map_err(|error| {
        match error {
            FilterError::Thrown(thrown) => thrown,
            error @ FilterError::Unsupported(_) => Thrown::new("Error", error.to_string(), 0),
        }
    })
}

/// `strlen()`.
pub fn strlen(arguments: &[&Value]) -> Outcome {
    Ok(length(ops::to_string(argument(arguments, 0))?.len()))
}

/// `str_contains()`.
pub fn str_contains(arguments: &[&Value]) -> Outcome {
    let needle = argument(arguments, 1).text()?;
    Ok(argument(arguments, 0).text()?.contains(&needle).into())
}

/// `str_ends_with()`.
pub fn str_ends_with(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    let end = ops::to_string(argument(arguments, 1))?;
    Ok(text.as_bytes().ends_with(end.as_bytes()).into())
}

/// `str_replace()`.
pub fn str_replace(arguments: &[&Value]) -> Outcome {
    let [search, replace, subject] = [0, 1, 2].map(|index| argument(arguments, index));
    functions::str_replace(search, replace, subject).map(|(text, _)| text)
}

/// `mb_detect_encoding()` with the order of PHP: ASCII, then UTF-8.
pub fn mb_detect_encoding(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    Ok(if text.as_bytes().is_ascii() {
        "ASCII".into()
    } else if std::str::from_utf8(text.as_bytes()).is_ok() {
        "UTF-8".into()
    } else {
        false.into()
    })
}

/// `mb_convert_case()` to lower case (1) or to upper case (0).
pub fn mb_convert_case(arguments: &[&Value]) -> Outcome {
    let text = argument(arguments, 0).text()?;
    Ok(match ops::to_int(argument(arguments, 1)) {
        0 => text.to_uppercase().into(),
        _ => text.to_lowercase().into(),
    })
}

/// `count()`.
pub fn count(arguments: &[&Value]) -> Outcome {
    match argument(arguments, 0) {
        Value::Array(array) => Ok(length(array.len())),
        value => match value.as_object().and_then(|object| object.php_count()) {
            Some(count) => Ok(count?.into()),
            None => value.call("count", &[]),
        },
    }
}

/// `current()`: the first element, because the values here have no position.
pub fn current(arguments: &[&Value]) -> Outcome {
    Ok(array(arguments, 0)
        .first()
        .map_or_else(|| false.into(), |(_, value)| value.clone()))
}

/// `array_keys()`, of all elements or of those that are equal to a value.
pub fn array_keys(arguments: &[&Value]) -> Outcome {
    let array = array(arguments, 0);
    let is_strict = argument(arguments, 2).is_truthy();
    let keeps = |value: &Value| match arguments.get(1) {
        None => true,
        Some(wanted) if is_strict => same(value, wanted),
        Some(wanted) => loose(value, wanted),
    };
    let keys = array.iter().filter(|(_, value)| keeps(value));
    Ok(PhpArray::list(keys.map(|(key, _)| key.to_value())).into())
}

/// `array_key_first()`.
pub fn array_key_first(arguments: &[&Value]) -> Outcome {
    Ok(array(arguments, 0)
        .first()
        .map_or(Value::Null, |(key, _)| key.to_value()))
}

/// The texts of the elements of the other arrays.
fn other_texts(arguments: &[&Value]) -> Outcome<Vec<Vec<String>>> {
    (1..arguments.len())
        .map(|index| array(arguments, index).values().map(Value::text).collect())
        .collect()
}

/// The elements of the first array that `keep` takes.
fn filter(arguments: &[&Value], keep: impl Fn(&Key, &Value) -> Outcome<bool>) -> Outcome<PhpArray> {
    let mut kept = PhpArray::new();
    for (key, value) in array(arguments, 0).iter() {
        if keep(key, value)? {
            kept.insert(key.clone(), value.clone());
        }
    }
    Ok(kept)
}

/// `array_diff()`.
pub fn array_diff(arguments: &[&Value]) -> Outcome {
    let others = other_texts(arguments)?;
    let kept = filter(arguments, |_, value| {
        let text = value.text()?;
        Ok(!others.iter().any(|other| other.contains(&text)))
    });
    Ok(kept?.into())
}

/// `array_intersect()`.
pub fn array_intersect(arguments: &[&Value]) -> Outcome {
    let others = other_texts(arguments)?;
    let kept = filter(arguments, |_, value| {
        let text = value.text()?;
        Ok(others.iter().all(|other| other.contains(&text)))
    });
    Ok(kept?.into())
}

/// `array_diff_key()`.
pub fn array_diff_key(arguments: &[&Value]) -> Outcome {
    let others: Vec<PhpArray> = (1..arguments.len())
        .map(|index| array(arguments, index))
        .collect();
    let kept = filter(arguments, |key, _| {
        Ok(!others.iter().any(|other| other.contains_key(key)))
    });
    Ok(kept?.into())
}

/// `array_count_values()`.
pub fn array_count_values(arguments: &[&Value]) -> Outcome {
    let mut counts = PhpArray::new();
    for value in array(arguments, 0).values() {
        let Some(key) = Key::from_value(value) else {
            error_handler::warning(
                "array_count_values(): Can only count string and integer values, entry skipped",
            )?;
            continue;
        };
        let count = counts.get(&key).map_or(0, ops::to_int);
        counts.insert(key, (count + 1).into());
    }
    Ok(counts.into())
}

/// `serialize()`.
pub fn serialize(arguments: &[&Value]) -> Outcome {
    try_serialize(argument(arguments, 0)).map(Value::String)
}

/// `unserialize($data, ['allowed_classes' => $classes])`.
pub fn unserialize(arguments: &[&Value]) -> Outcome {
    let data = ops::to_string(argument(arguments, 0))?;
    let allowed = argument(arguments, 1).item(&"allowed_classes".into())?;
    let mut classes = Classes::new();
    if let Value::Array(names) = &allowed {
        for name in names.values() {
            let name = name.text()?;
            match unserialize::maker_of(&name) {
                Some(maker) => classes.allow_with_try(&name, maker),
                None => classes.allow(&name),
            };
        }
    }
    let takes_all = matches!(allowed, Value::Null | Value::Bool(true));
    if takes_all {
        unserialize::add_registered(&mut classes);
    }
    let constants = Registry::default();
    let mut reader = Unserializer::new(&classes, &constants);
    if takes_all {
        reader = reader.allow_all();
    }
    let value = reader.unserialize(data.as_bytes())?;
    Ok(value.unwrap_or_else(|| false.into()))
}

static CONSTANTS: RwLock<BTreeMap<&'static str, Value>> = RwLock::new(BTreeMap::new());

/// Tells `defined()` and `constant()` about a constant of a class, such as
/// `Imagine\Image\ImageInterface::FILTER_BOX`.
pub fn register_constant(name: &'static str, value: impl Into<Value>) {
    CONSTANTS
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(name, value.into());
}

/// `defined()` of a constant that is registered.
pub fn defined(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?;
    let constants = CONSTANTS.read().unwrap_or_else(PoisonError::into_inner);
    Ok(constants.contains_key(name.trim_start_matches('\\')).into())
}

/// `constant()` of a constant that is registered.
pub fn constant(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?;
    let constants = CONSTANTS.read().unwrap_or_else(PoisonError::into_inner);
    constants
        .get(name.trim_start_matches('\\'))
        .cloned()
        .ok_or_else(|| Thrown::new("Error", format!("Undefined constant {name}"), 0))
}

/// `interface_exists()`.
pub fn interface_exists(arguments: &[&Value]) -> Outcome {
    class_exists(arguments)
}

/// `method_exists()` of an object.
pub fn method_exists(arguments: &[&Value]) -> Outcome {
    let method = argument(arguments, 1).text()?;
    let class = match argument(arguments, 0) {
        Value::Object(object) => {
            // An object of a port has its class as a Rust type.
            let mut methods = object.methods().into_iter();
            if methods.any(|known| known.eq_ignore_ascii_case(&method)) {
                return Ok(true.into());
            }
            object.class().to_owned()
        }
        value => value.text()?,
    };
    Ok(class_table::method(&class, &method).is_some().into())
}

/// `property_exists()`, for a property of the class and for one that only the object has.
pub fn property_exists(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 1).text()?;
    let class = match argument(arguments, 0) {
        Value::Object(object) if object.properties().contains_key(&name.as_str().into()) => {
            return Ok(true.into());
        }
        Value::Object(object) => object.class().to_owned(),
        value => value.text()?,
    };
    Ok(crate::reflection::has_property(&class, &name).into())
}

/// `md5()`.
pub fn md5(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    hash(b"md5", text.as_bytes(), Output::Hex).map(Value::String)
}

/// The start and the end of `$offset` and `$length` in `size` elements. A
/// number below 0 counts from the end, and null is the rest.
fn window(size: usize, offset: &Value, count: &Value) -> (usize, usize) {
    let size = i64::try_from(size).unwrap_or(i64::MAX);
    let offset = ops::to_int(offset);
    let start = if offset < 0 { size + offset } else { offset }.clamp(0, size);
    let end = match count {
        Value::Null => size,
        count => match ops::to_int(count) {
            count if count < 0 => size + count,
            count => start.saturating_add(count),
        },
    };
    let position = |at: i64| usize::try_from(at).unwrap_or_default();
    (position(start), position(end.clamp(start, size)))
}

/// `assert()`, which does nothing in production.
pub const fn assert(_arguments: &[&Value]) -> Outcome {
    Ok(Value::Bool(true))
}

/// `ini_get()` of the settings that the code reads, with PHP's defaults.
pub fn ini_get(arguments: &[&Value]) -> Outcome {
    Ok(match argument(arguments, 0).text()?.as_str() {
        "max_input_vars" => "1000".into(),
        _ => false.into(),
    })
}

/// `array_intersect_key()`.
pub fn array_intersect_key(arguments: &[&Value]) -> Outcome {
    let others: Vec<PhpArray> = (1..arguments.len())
        .map(|index| array(arguments, index))
        .collect();
    let kept = filter(arguments, |key, _| {
        Ok(others.iter().all(|other| other.contains_key(key)))
    });
    Ok(kept?.into())
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::ops::compare;
    use php2rs_compatibility_tools::value::{PhpArray, Value};
    use rstest::rstest;

    use crate::{Outcome, Php, php, same};

    type Function = fn(&[&Value]) -> Outcome;
    type Changing = fn(&mut Value, &[&Value]) -> Outcome;

    /// The recorded calls of a function: the arguments and the result.
    fn recorded(name: &str) -> Vec<(Vec<Value>, Value)> {
        let recorded: Value = include_str!("../../tests/data/more_functions.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let calls = recorded
            .pairs()
            .unwrap()
            .into_iter()
            .filter_map(|(_, call)| {
                let mut parts = call.pairs().unwrap().into_iter().map(|(_, part)| part);
                let called = parts.next().unwrap();
                let mut arguments: Vec<Value> = parts.map(closure_of).collect();
                let result = arguments.pop().unwrap();
                (called.text().unwrap() == name).then_some((arguments, result))
            });
        calls.collect()
    }

    /// A value of the recorded call, with the closure for its name.
    fn closure_of(value: Value) -> Value {
        match value.text().ok().as_deref() {
            Some("@upper") => {
                php::closure(|arguments| php::mb_strtoupper(&[&arguments[0].item(&0.into())?]))
            }
            Some("@json") => php::closure(|arguments| php::json_encode(&[&arguments[0]])),
            Some("@compare") => php::closure(|arguments| {
                let order = compare(&arguments[0], &arguments[1]);
                Ok((order as i64).into())
            }),
            Some("@length") => php::closure(|arguments| {
                let (a, b) = lengths(arguments)?;
                Ok((a.cmp(&b) as i64).into())
            }),
            Some("@longer") => php::closure(|arguments| {
                let (a, b) = lengths(arguments)?;
                Ok((a > b).into())
            }),
            Some("@contradiction") => php::closure(|arguments| {
                let (a, b) = lengths(arguments)?;
                Ok(if a > b { 1 } else { -1 }.into())
            }),
            _ => value,
        }
    }

    fn lengths(arguments: &[Value]) -> Outcome<(usize, usize)> {
        Ok((arguments[0].text()?.len(), arguments[1].text()?.len()))
    }

    fn result_of(outcome: Outcome) -> Value {
        outcome.unwrap_or_else(|thrown| {
            let message = thrown.message.to_string_lossy();
            PhpArray::list([thrown.class.as_str().into(), message.as_ref().into()]).into()
        })
    }

    /// The calls whose result differs from the one of PHP.
    fn differences(
        name: &str,
        call: impl Fn(&[Value]) -> Value,
    ) -> Vec<(Vec<Value>, Value, Value)> {
        let calls = recorded(name);
        assert!(!calls.is_empty(), "no call of {name} is recorded");
        let results = calls.into_iter().map(|(arguments, expected)| {
            let found = call(&arguments);
            (arguments, expected, found)
        });
        results
            .filter(|(_, expected, found)| !same(expected, found))
            .collect()
    }

    /// The calls of `oracle/record_more_functions.php`.
    #[rstest]
    #[case::array_replace("array_replace", php::array_replace)]
    #[case::array_intersect_key("array_intersect_key", php::array_intersect_key)]
    #[case::hexdec("hexdec", php::hexdec)]
    #[case::md5("md5", php::md5)]
    #[case::is_object("is_object", php::is_object)]
    #[case::is_iterable("is_iterable", php::is_iterable)]
    #[case::is_numeric("is_numeric", php::is_numeric)]
    #[case::str_repeat("str_repeat", php::str_repeat)]
    #[case::strrpos("strrpos", php::strrpos)]
    #[case::stripos("stripos", php::stripos)]
    #[case::substr_count("substr_count", php::substr_count)]
    #[case::substr_replace("substr_replace", php::substr_replace)]
    #[case::mb_strlen("mb_strlen", php::mb_strlen)]
    #[case::preg_replace_callback("preg_replace_callback", php::preg_replace_callback)]
    #[case::preg_split("preg_split", php::preg_split)]
    #[case::rawurlencode("rawurlencode", php::rawurlencode)]
    #[case::addslashes("addslashes", php::addslashes)]
    #[case::htmlentities("htmlentities", php::htmlentities)]
    #[case::number_format("number_format", php::number_format)]
    #[case::strcasecmp("strcasecmp", php::strcasecmp)]
    #[case::function_exists("function_exists", php::function_exists)]
    #[case::date("date", php::date)]
    fn a_function_gives_the_result_of_php(#[case] name: &str, #[case] function: Function) {
        let differences = differences(name, |arguments| {
            result_of(function(&arguments.iter().collect::<Vec<_>>()))
        });
        assert!(differences.is_empty(), "{differences:?}");
    }

    #[rstest]
    fn a_function_is_called_by_its_name(
        #[values("is_numeric", "is_object", "mb_strlen", "md5")] name: &str,
    ) {
        let differences = differences(name, |arguments| {
            result_of(php::call_by_name(
                name,
                &arguments.iter().collect::<Vec<_>>(),
            ))
        });
        assert!(differences.is_empty(), "{differences:?}");
    }

    #[rstest]
    #[case::ksort("ksort", php::ksort)]
    #[case::krsort("krsort", php::krsort)]
    #[case::array_splice("array_splice", php::array_splice)]
    #[case::usort("usort", php::usort)]
    #[case::array_push("array_push", php::array_push)]
    fn a_function_changes_its_argument_as_in_php(#[case] name: &str, #[case] function: Changing) {
        let differences = differences(name, |arguments| {
            let mut list = arguments[0].clone();
            let others: Vec<&Value> = arguments[1..].iter().collect();
            let result = result_of(function(&mut list, &others));
            PhpArray::list([result, list]).into()
        });
        assert!(differences.is_empty(), "{differences:?}");
    }

    #[rstest]
    #[case::without("App\\Known", true)]
    #[case::with("\\App\\Known", true)]
    #[case::unknown("\\App\\Unknown", false)]
    fn a_class_exists_with_and_without_the_first_backslash(
        #[case] class: &str,
        #[case] expected: bool,
    ) {
        crate::Class::new("App\\Known").register();

        assert_eq!(
            super::class_exists(&[&class.into()]).unwrap(),
            expected.into()
        );
    }
}
