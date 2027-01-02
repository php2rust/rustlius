//! `is_callable()`, and the call of a function by its name.

use std::collections::HashSet;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use php2rs_compatibility_tools::value::{Key, Thrown, Value, numeric, object_id, ops};
use symfony_type_info::class_table;

use super::argument;
use crate::{Outcome, Php, call_static, php};

/// The functions of PHP and of the libraries, recorded by
/// `oracle/record_functions.php`.
static FUNCTIONS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let recorded = include_str!("../../data/functions.json");
    serde_json::from_str(recorded).unwrap_or_default()
});

/// `$name(...)` of a text: a static method or one of the functions whose
/// names the code of the shop passes on.
pub fn call_by_name(name: &str, arguments: &[&Value]) -> Outcome {
    if let Some((class, method)) = name.split_once("::") {
        return call_static(class, method, arguments);
    }
    let name = name.trim_start_matches('\\').to_ascii_lowercase();
    if name == "intval" {
        return Ok(php::intval(argument(arguments, 0)));
    }
    let Some(function) = function(&name) else {
        let message = format!("Call to undefined function {name}()");
        return Err(Thrown::new("Error", message, 0));
    };
    function(arguments)
}

/// The functions of [`php`] with these names.
macro_rules! functions {
    ($name:expr; $($function:ident)*) => {
        match $name {
            $(stringify!($function) => Some(php::$function),)*
            _ => None,
        }
    };
}

/// A function that gives a value of its arguments, by its name.
fn function(name: &str) -> Option<fn(&[&Value]) -> Outcome> {
    functions! { name; abs array_flip array_keys array_sum array_values basename bin2hex ceil count floor get_class get_debug_type gettype hexdec is_array is_int is_iterable is_numeric is_object is_scalar is_string ltrim mb_strlen mb_strtolower mb_strtoupper md5 rawurldecode rawurlencode rtrim strlen strtolower strtoupper trim ucfirst }
}

/// `hexdec($text)`.
pub fn hexdec(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    Ok(match numeric::hexdec(text.as_bytes()) {
        numeric::Number::Int(number) => number.into(),
        numeric::Number::Float(number) => number.into(),
    })
}

/// Whether `$class::$method()` can be called without an object.
fn is_static_method(class: &str, method: &str) -> bool {
    class_table::get(class.trim_start_matches('\\')).is_some_and(|class| {
        let mut methods = class.info.methods.iter();
        methods.any(|one| one.is_static() && one.name.eq_ignore_ascii_case(method))
    })
}

/// `is_callable($value)`: the name of a function or of a static method, an
/// object with `__invoke()`, or a class or an object with a method.
pub fn is_callable(arguments: &[&Value]) -> Outcome {
    let has_method = |object: &Value, method: &str| {
        let methods = object.as_object().map(|object| object.methods());
        let mut methods = methods.into_iter().flatten();
        methods.any(|one| one.eq_ignore_ascii_case(method))
    };
    let value = argument(arguments, 0);
    let is_callable = match value {
        Value::String(_) => {
            let text = value.text()?;
            match text.split_once("::") {
                Some((class, method)) => is_static_method(class, method),
                None => FUNCTIONS.contains(&text.trim_start_matches('\\').to_ascii_lowercase()),
            }
        }
        Value::Array(pair) if pair.len() == 2 => {
            match (pair.get(&Key::Int(0)), pair.get(&Key::Int(1))) {
                (Some(class @ Value::String(_)), Some(method @ Value::String(_))) => {
                    is_static_method(&class.text()?, &method.text()?)
                }
                (Some(object), Some(method @ Value::String(_))) => {
                    has_method(object, &method.text()?)
                }
                _ => false,
            }
        }
        Value::Object(object) => object.class() == "Closure" || has_method(value, "__invoke"),
        _ => false,
    };
    Ok(is_callable.into())
}

/// `function_exists($name)`.
pub fn function_exists(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?.to_ascii_lowercase();
    let name = name.strip_prefix('\\').unwrap_or(&name);
    Ok(FUNCTIONS.contains(name).into())
}

/// `spl_object_id($object)`: a number for the object, as long as it exists.
pub fn spl_object_id(arguments: &[&Value]) -> Outcome {
    let object = argument(arguments, 0).as_object();
    let id = object.map_or(0, object_id::spl_object_id);
    Ok(i64::try_from(id).unwrap_or(i64::MAX).into())
}

/// `spl_object_hash($object)`: a text for the object, as long as it exists.
pub fn spl_object_hash(arguments: &[&Value]) -> Outcome {
    let object = argument(arguments, 0).as_object();
    let id = object.map_or(0, object_id::spl_object_id);
    Ok(format!("{id:032x}").into())
}

/// `uniqid()`: the time in microseconds.
pub fn uniqid(_: &[&Value]) -> Outcome {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.unwrap_or_default();
    Ok(format!("{:08x}{:05x}", now.as_secs(), now.subsec_micros()).into())
}

/// `is_countable($value)`.
pub fn is_countable(arguments: &[&Value]) -> Outcome {
    let value = argument(arguments, 0);
    Ok((matches!(value, Value::Array(_)) || value.is_a("Countable")).into())
}
