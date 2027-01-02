//! The functions and the language constructs of PHP that the methods use. A
//! function gets its arguments as one list, as the methods do.

use std::collections::BTreeSet;
use std::sync::{Arc, PoisonError, RwLock};

use php2rs_compatibility_tools::value::date_interval::DateInterval;
use php2rs_compatibility_tools::value::datetime::{DateTime, date_default_timezone_get};
use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpString, Thrown, Value, date_create, functions, ops,
};
use php2rs_doctrine_orm::object;
use symfony_deprecation_contracts as deprecation;
use symfony_property_access::PropertyAccessorInterface as _;
use symfony_property_access::dependency_injection::PropertyAccessorObject;
use symfony_type_info::class_table;

pub use crate::class::declared_closure;
pub use crate::functions::*;
use crate::value::{owned, same};
use crate::{Outcome, Php, construct, exception, loose};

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

/// `function (Options $options)`: a closure that gives the value of an
/// option. The options resolver knows it by the type of its parameter.
pub fn lazy_option(body: impl Fn(&[Value]) -> Outcome + Send + Sync + 'static) -> Value {
    declared_closure(
        "",
        "(Symfony\\Component\\OptionsResolver\\Options $options): mixed",
        body,
    )
}

/// `$object->$method(...)`.
pub fn bound(object: &Value, method: &'static str) -> Value {
    let function = object
        .as_object()
        .and_then(|object| class_table::method(object.class(), method));
    let object = object.clone();
    let closure = Closure::throwing(move |arguments| {
        object.call(method, &arguments.iter().collect::<Vec<_>>())
    });
    let closure = match function {
        Some(function) => closure.with_reflection(function),
        None => closure,
    };
    Value::Object(Arc::new(closure))
}

/// `$accessor->setValue($target, $path, $value)`: the changed `$target`,
/// which PHP has by reference. `arguments` are those of the call.
pub fn set_at_path(accessor: &Value, arguments: &[&Value]) -> Outcome {
    let [target, path, value] = [0, 1, 2].map(|index| argument(arguments, index));
    let Some(accessor) = PropertyAccessorObject::of(accessor) else {
        accessor.call("setValue", arguments)?;
        return Ok(target.clone());
    };
    let text = match path {
        Value::Object(path) => Value::Object(Arc::clone(path)).call("__toString", &[])?,
        text => text.clone(),
    }
    .text()?;
    let mut target = target.clone();
    accessor
        .set_value(&mut target, text.as_str().into(), value.clone())
        .map_err(|error| error.to_thrown())?;
    Ok(target)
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

/// What the code in a `try` does when it does not throw.
#[derive(Clone, Debug)]
pub enum Flow {
    /// It goes on after the `try`.
    Next,
    /// `return $value`.
    Return(Value),
    /// `continue`.
    Continue,
    /// `break`.
    Break,
}

/// The code in a `try`.
pub fn attempt<T>(body: impl FnOnce() -> Outcome<T>) -> Outcome<T> {
    body()
}

/// Whether a `catch` of `classes` gets `thrown`.
pub fn is_thrown(thrown: &Thrown, classes: &[&str]) -> bool {
    classes.iter().any(|class| exception::is_a(thrown, class))
}

/// Keeps the classes and interfaces above each exception of the libraries,
/// for [`is_thrown`].
pub fn register_exceptions(above: impl IntoIterator<Item = (String, Vec<String>)>) {
    exception::register_exceptions(above.into_iter().collect());
}

/// The exception object that a `catch` gets.
pub fn caught(thrown: Thrown) -> Value {
    exception::caught(thrown)
}

/// `throw $exception`.
pub fn to_thrown(exception: &Value) -> Thrown {
    exception::thrown(exception)
}

/// `throw new $class(...$arguments)`.
pub fn exception(class: &str, arguments: &[&Value]) -> Outcome<Thrown> {
    if !exception::is_native(class) && object::find_method(class, "__construct").is_some() {
        return construct(class, arguments).map(|exception| to_thrown(&exception));
    }
    if !exception::is_native(class)
        && let Some(made) = crate::service::construct(class, &owned(arguments))
    {
        return made.map(|exception| to_thrown(&exception));
    }
    exception::plain(class, arguments)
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

/// Gives the clone of an object that is not declared with [`crate::Class`].
type Cloner = fn(&Value) -> Option<Value>;

static CLONERS: RwLock<Vec<(&str, Cloner)>> = RwLock::new(Vec::new());

/// Tells how `clone` makes an object of `class`.
pub fn register_cloner(class: &'static str, cloner: Cloner) {
    let mut cloners = CLONERS.write().unwrap_or_else(PoisonError::into_inner);
    if !cloners.iter().any(|(known, _)| *known == class) {
        cloners.push((class, cloner));
    }
}

/// The clone of an object of a registered class.
fn registered_clone(value: &Value) -> Option<Value> {
    let class = value.as_object()?.class();
    let cloners = CLONERS.read().unwrap_or_else(PoisonError::into_inner);
    let cloner = cloners.iter().find(|(known, _)| *known == class)?.1;
    drop(cloners);
    cloner(value)
}

/// `clone $value`.
pub fn clone(value: &Value) -> Outcome {
    if let Some(clone) = registered_clone(value) {
        return Ok(clone);
    }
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

/// `array_map()`. One array keeps its keys; of more arrays, the callback (or
/// without one, a list) gets one element of each.
pub fn array_map(arguments: &[&Value]) -> Outcome {
    let (callback, arrays) = arguments.split_first().unwrap_or((&&Value::Null, &[]));
    if let [only] = arrays {
        let mut result = PhpArray::new();
        for (key, value) in array(only)?.iter() {
            let value = if callback.is_null() {
                value.clone()
            } else {
                callback.run(&[value])?
            };
            result.insert(key.clone(), value);
        }
        return Ok(result.into());
    }
    let lists: Vec<Vec<Value>> = arrays
        .iter()
        .map(|list| Ok(array(list)?.values().cloned().collect()))
        .collect::<Result<_, Thrown>>()?;
    let length = lists.iter().map(Vec::len).max().unwrap_or(0);
    let mut result = Vec::with_capacity(length);
    for index in 0..length {
        let row = lists
            .iter()
            .map(|list| list.get(index).unwrap_or(&Value::Null));
        result.push(if callback.is_null() {
            PhpArray::list(row.cloned()).into()
        } else {
            callback.run(&row.collect::<Vec<_>>())?
        });
    }
    Ok(PhpArray::list(result).into())
}

/// `array_filter()`, with the flags `ARRAY_FILTER_USE_BOTH` (1) and
/// `ARRAY_FILTER_USE_KEY` (2).
pub fn array_filter(arguments: &[&Value]) -> Outcome {
    let callback = argument(arguments, 1);
    let mode = match argument(arguments, 2) {
        Value::Int(mode) => *mode,
        _ => 0,
    };
    let mut result = PhpArray::new();
    for (key, value) in array(argument(arguments, 0))?.iter() {
        let key_value = || Value::from(key.clone());
        let keeps = match mode {
            _ if callback.is_null() => value.is_truthy(),
            1 => callback.run(&[value, &key_value()])?.is_truthy(),
            2 => callback.run(&[&key_value()])?.is_truthy(),
            _ => callback.run(&[value])?.is_truthy(),
        };
        if keeps {
            result.insert(key.clone(), value.clone());
        }
    }
    Ok(result.into())
}

/// `array_unique()`: the first one of the elements with the same text.
pub fn array_unique(arguments: &[&Value]) -> Outcome {
    let mut texts = BTreeSet::new();
    let mut result = PhpArray::new();
    for (key, value) in array(argument(arguments, 0))?.iter() {
        if texts.insert(ops::to_string(value)?.as_bytes().to_vec()) {
            result.insert(key.clone(), value.clone());
        }
    }
    Ok(result.into())
}

/// `implode()`; with the array alone, there is no separator.
pub fn implode(arguments: &[&Value]) -> Outcome {
    let (separator, parts) = match arguments {
        [parts] => (PhpString::default(), *parts),
        _ => (
            ops::to_string(argument(arguments, 0))?,
            argument(arguments, 1),
        ),
    };
    let parts = array(parts)?
        .values()
        .map(|value| ops::to_string(value).map(|text| text.as_bytes().to_vec()))
        .collect::<Outcome<Vec<_>>>()?;
    Ok(PhpString::from(parts.join(separator.as_bytes())).into())
}

/// `str_starts_with()`.
pub fn str_starts_with(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    let start = ops::to_string(argument(arguments, 1))?;
    Ok(text.as_bytes().starts_with(start.as_bytes()).into())
}

/// `array_unshift()`.
pub fn array_unshift(list: &mut Value, arguments: &[&Value]) -> Outcome {
    let before = PhpArray::list(arguments.iter().map(|&value| value.clone()));
    *list = functions::array_merge(&[before.into(), list.clone()])?.into();
    Ok(Value::from(
        i64::try_from(array(list)?.len()).unwrap_or(i64::MAX),
    ))
}

/// `array_sum()`.
pub fn array_sum(arguments: &[&Value]) -> Outcome {
    array(argument(arguments, 0))?
        .values()
        .try_fold(Value::from(0), |sum, value| ops::add(&sum, value))
}

/// `array_key_exists()`.
pub fn array_key_exists(arguments: &[&Value]) -> Outcome {
    let key = key(argument(arguments, 0))?;
    Ok(array(argument(arguments, 1))?.contains_key(&key).into())
}

/// `iterator_to_array()`.
pub fn iterator_to_array(arguments: &[&Value]) -> Outcome {
    let mut array = PhpArray::new();
    for (name, value) in argument(arguments, 0).pairs()? {
        array.insert(key(&name)?, value);
    }
    Ok(array.into())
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
