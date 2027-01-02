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
    Ok((php_reflection::class_info(&class).is_some() || class_table::exists(&class)).into())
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
    let constants = Registry::default();
    let mut reader = Unserializer::new(&classes, &constants);
    if matches!(allowed, Value::Null | Value::Bool(true)) {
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
    let class = match argument(arguments, 0) {
        Value::Object(object) => object.class().to_owned(),
        value => value.text()?,
    };
    let method = argument(arguments, 1).text()?;
    Ok(class_table::method(&class, &method).is_some().into())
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
