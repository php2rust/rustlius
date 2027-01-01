//! The functions and the language constructs of PHP that the methods use. A
//! function gets its arguments as one list, as the methods do.

use php2rs_compatibility_tools::value::date_interval::DateInterval;
use php2rs_compatibility_tools::value::datetime::{DateTime, date_default_timezone_get};
use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpString, Thrown, Value, date_create, functions, ops,
};
use php2rs_doctrine_orm::object;
use symfony_deprecation_contracts as deprecation;

use crate::value::same;
use crate::{Outcome, Php, loose};

static NULL: Value = Value::Null;

fn argument<'a>(arguments: &[&'a Value], index: usize) -> &'a Value {
    arguments.get(index).copied().unwrap_or(&NULL)
}

fn array(value: &Value) -> Outcome<&PhpArray> {
    value.as_array().ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "An argument must be of type array, {} given",
                value.debug_type()
            ),
            0,
        )
    })
}

/// A PHP closure.
pub fn closure(body: impl Fn(&[Value]) -> Outcome + Send + Sync + 'static) -> Value {
    Closure::throwing_object(body)
}

/// The arguments of a variadic parameter.
pub fn rest(arguments: &[Value], from: usize) -> Value {
    PhpArray::list(arguments.iter().skip(from).cloned()).into()
}

/// The elements of `...$values` in a call.
pub fn values(values: &Value) -> Outcome<Vec<Value>> {
    Ok(values
        .pairs()?
        .into_iter()
        .map(|(_, value)| value)
        .collect())
}

/// `$value::class`.
pub fn class_of(value: &Value) -> Value {
    value
        .as_object()
        .map_or(Value::Null, |object| object.class().into())
}

/// A call of an abstract method.
pub fn abstract_method(class: &str, method: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("Cannot call abstract method {class}::{method}()"),
        0,
    )
}

/// `new $class($message, $code)` of an exception.
pub fn exception(class: &str, arguments: &[&Value]) -> Outcome<Thrown> {
    let message = ops::to_string(argument(arguments, 0))?;
    Ok(Thrown::new(
        class,
        message,
        ops::to_int(argument(arguments, 1)),
    ))
}

/// `new DateTime($text)` or `new DateInterval($text)`; `None` for a class that is not one of the dates.
pub(crate) fn date(class: &str, arguments: &[&Value]) -> Option<Outcome> {
    if class == "DateInterval" {
        let text = match ops::to_string(argument(arguments, 0)) {
            Ok(text) => text,
            Err(thrown) => return Some(Err(thrown)),
        };
        return Some(match DateInterval::new(text.as_bytes()) {
            Ok(Ok(interval)) => Ok(Value::new_object(interval)),
            Ok(Err(message)) => Err(Thrown::new(
                "DateMalformedIntervalStringException",
                [b"DateInterval::__construct(): ", message.as_bytes()].concat(),
                0,
            )),
            Err(unsupported) => Err(Thrown::new("Error", format!("{unsupported:?}"), 0)),
        });
    }
    let is_mutable = match class {
        "DateTime" => true,
        "DateTimeImmutable" => false,
        _ => return None,
    };
    let text = match arguments.first() {
        Some(text) => match ops::to_string(text) {
            Ok(text) => text,
            Err(thrown) => return Some(Err(thrown)),
        },
        None => PhpString::from("now"),
    };
    let zone = Some(date_default_timezone_get());
    Some(match date_create::date_create(text.as_bytes(), zone) {
        Ok(Ok(date)) if is_mutable => Ok(DateTime::object(date)),
        Ok(Ok(date)) => Ok(date.object()),
        Ok(Err(message)) => Err(Thrown::new("DateMalformedStringException", message, 0)),
        Err(unsupported) => Err(Thrown::new("Error", format!("{unsupported:?}"), 0)),
    })
}

/// `clone $value`.
pub fn clone(value: &Value) -> Outcome {
    if let Some(date) = value
        .as_object()
        .and_then(|object| object.downcast_ref::<DateTime>())
    {
        return Ok(DateTime::object(date.get()));
    }
    match value.as_object() {
        Some(object) => object::clone_object(object).map(Value::Object),
        None => Err(Thrown::new(
            "Error",
            "__clone method called on non-object",
            0,
        )),
    }
}

/// `$a . $b . $c`.
pub fn concat(parts: &[&Value]) -> Outcome {
    let mut text = Vec::new();
    for part in parts {
        text.extend_from_slice(ops::to_string(part)?.as_bytes());
    }
    Ok(PhpString::from(text).into())
}

/// `(string) $value`.
pub fn strval(value: &Value) -> Outcome {
    ops::to_string(value).map(Value::from)
}

/// `(int) $value`.
pub fn intval(value: &Value) -> Value {
    ops::to_int(value).into()
}

/// `(float) $value`.
pub fn floatval(value: &Value) -> Value {
    ops::to_float(value).into()
}

/// `$array[$a][$b] = $value`; `None` in the path is `[]`.
pub fn assign(array: &mut Value, path: &[Option<Value>], value: Value) -> Outcome<()> {
    let Some((first, rest)) = path.split_first() else {
        *array = value;
        return Ok(());
    };
    if array.is_null() {
        *array = PhpArray::new().into();
    }
    if let Value::Object(object) = array
        && rest.is_empty()
        && let Some(done) = object.offset_set(first.as_ref(), value.clone())
    {
        return done;
    }
    let Value::Array(items) = array else {
        return Err(Thrown::new(
            "Error",
            "Cannot use a scalar value as an array",
            0,
        ));
    };
    let key = first.as_ref().map(key).transpose()?;
    let mut inner = key
        .as_ref()
        .and_then(|key| items.get(key).cloned())
        .unwrap_or(Value::Null);
    assign(&mut inner, rest, value)?;
    if let Some(key) = key {
        items.insert(key, inner);
        return Ok(());
    }
    items.push(inner).map(drop).map_err(|_| {
        Thrown::new(
            "Error",
            "Cannot add element to the array as the next element is already occupied",
            0,
        )
    })
}

/// `unset($array[$key])`.
pub fn unset(array: &mut Value, name: &Value) -> Outcome<()> {
    if let Value::Array(items) = array {
        items.remove(&key(name)?);
    }
    Ok(())
}

/// The key that a value is in an array.
pub fn key(value: &Value) -> Outcome<Key> {
    Key::from_value(value).ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "Cannot access offset of type {} on array",
                value.debug_type()
            ),
            0,
        )
    })
}

/// `sprintf()`.
pub fn sprintf(arguments: &[&Value]) -> Outcome {
    let format = ops::to_string(argument(arguments, 0))?;
    let rest: Vec<Value> = arguments
        .iter()
        .skip(1)
        .map(|&value| match value {
            Value::Object(_) => strval(value),
            value => Ok(value.clone()),
        })
        .collect::<Outcome<_>>()?;
    symfony_config::php::sprintf(format.as_bytes(), &rest)
        .map(|text| PhpString::from(text).into())
        .map_err(|error| Thrown::new("ValueError", error.to_string(), 0))
}

/// `trim()`.
pub fn trim(arguments: &[&Value]) -> Outcome {
    functions::trim(argument(arguments, 0), arguments.get(1).copied()).map(Value::from)
}

/// `strtoupper()`.
pub fn strtoupper(arguments: &[&Value]) -> Outcome {
    functions::strtoupper(argument(arguments, 0)).map(Value::from)
}

/// `substr()`.
pub fn substr(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    let bytes = text.as_bytes();
    let length = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
    let from_end = |position: i64| {
        if position < 0 {
            (length + position).max(0)
        } else {
            position.min(length)
        }
    };
    let start = from_end(ops::to_int(argument(arguments, 1)));
    let end = match argument(arguments, 2) {
        Value::Null => length,
        value => match ops::to_int(value) {
            count if count < 0 => (length + count).max(start),
            count => start.saturating_add(count).min(length),
        },
    };
    let position = |at: i64| usize::try_from(at).unwrap_or(0);
    Ok(PhpString::from(bytes[position(start)..position(end)].to_vec()).into())
}

/// `is_string()`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]
pub fn is_string(arguments: &[&Value]) -> Outcome {
    Ok(matches!(argument(arguments, 0), Value::String(_)).into())
}

/// `is_bool()`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]
pub fn is_bool(arguments: &[&Value]) -> Outcome {
    Ok(matches!(argument(arguments, 0), Value::Bool(_)).into())
}

/// `in_array()`.
pub fn in_array(arguments: &[&Value]) -> Outcome {
    find(arguments).map(|found| found.is_some().into())
}

/// `array_search()`.
pub fn array_search(arguments: &[&Value]) -> Outcome {
    Ok(find(arguments)?.map_or_else(|| false.into(), |key| key.to_value()))
}

fn find(arguments: &[&Value]) -> Outcome<Option<Key>> {
    let needle = argument(arguments, 0);
    let is_strict = argument(arguments, 2).is_truthy();
    Ok(array(argument(arguments, 1))?
        .iter()
        .find(|(_, value)| {
            if is_strict {
                same(value, needle)
            } else {
                loose(value, needle)
            }
        })
        .map(|(key, _)| key.clone()))
}

/// `array_reduce()`.
pub fn array_reduce(arguments: &[&Value]) -> Outcome {
    let mut carry = argument(arguments, 2).clone();
    for value in array(argument(arguments, 0))?.values() {
        carry = argument(arguments, 1).run(&[&carry, value])?;
    }
    Ok(carry)
}

/// `array_map()` with one array.
pub fn array_map(arguments: &[&Value]) -> Outcome {
    let mut result = PhpArray::new();
    for (key, value) in array(argument(arguments, 1))?.iter() {
        result.insert(key.clone(), argument(arguments, 0).run(&[value])?);
    }
    Ok(result.into())
}

/// `array_sum()`.
pub fn array_sum(arguments: &[&Value]) -> Outcome {
    array(argument(arguments, 0))?
        .values()
        .try_fold(Value::from(0), |sum, value| ops::add(&sum, value))
}

/// `array_values()`.
pub fn array_values(arguments: &[&Value]) -> Outcome {
    let values = array(argument(arguments, 0))?.values().cloned();
    Ok(PhpArray::list(values).into())
}

/// `array_merge()`.
pub fn array_merge(arguments: &[&Value]) -> Outcome {
    functions::array_merge(
        &arguments
            .iter()
            .map(|&array| array.clone())
            .collect::<Vec<_>>(),
    )
    .map(Value::from)
}

/// `array_fill()`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]
pub fn array_fill(arguments: &[&Value]) -> Outcome {
    let start = ops::to_int(argument(arguments, 0));
    let count = ops::to_int(argument(arguments, 1));
    let mut result = PhpArray::new();
    for key in start..start + count {
        result.insert(key, argument(arguments, 2).clone());
    }
    Ok(result.into())
}

/// `trigger_deprecation()`.
pub fn trigger_deprecation(arguments: &[&Value]) -> Outcome {
    let message = sprintf(arguments.get(2..).unwrap_or_default())?;
    deprecation::trigger_deprecation(
        ops::to_string(argument(arguments, 0))?.as_bytes(),
        ops::to_string(argument(arguments, 1))?.as_bytes(),
        ops::to_string(&message)?.as_bytes(),
    );
    Ok(Value::Null)
}
