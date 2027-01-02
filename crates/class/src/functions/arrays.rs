//! Functions for arrays and numbers.
//!
//! Upstream: none

use std::cmp::Ordering;

use php2rs_compatibility_tools::value::array::compare_keys;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, numeric, ops, random};

use super::{argument, array};
use crate::{Outcome, Php, array_object};

/// The flag `SORT_NUMERIC`.
const SORT_NUMERIC: i64 = 1;

/// `is_int()`.
pub fn is_int(arguments: &[&Value]) -> Outcome {
    Ok(matches!(argument(arguments, 0), Value::Int(_)).into())
}

/// `abs()`.
pub fn abs(arguments: &[&Value]) -> Outcome {
    let number = argument(arguments, 0);
    if ops::less(number, &0.into()) {
        ops::neg(number)
    } else {
        ops::add(number, &0.into())
    }
}

/// `random_int()`.
pub fn random_int(arguments: &[&Value]) -> Outcome {
    let [min, max] = [0, 1].map(|index| ops::to_int(argument(arguments, index)));
    random::random_int(min, max).map(Value::from)
}

/// `(array) $value`.
pub fn to_array(value: &Value) -> Outcome {
    Ok(match value {
        Value::Null => PhpArray::new().into(),
        Value::Array(_) => value.clone(),
        Value::Object(_) if value.is_a(array_object::CLASS) => value.call("getArrayCopy", &[])?,
        Value::Object(object) => object.properties().into(),
        value => PhpArray::list([value.clone()]).into(),
    })
}

/// `array_combine()`.
pub fn array_combine(arguments: &[&Value]) -> Outcome {
    let [keys, values] = [0, 1].map(|index| array(arguments, index));
    if keys.len() != values.len() {
        return Err(Thrown::new(
            "ValueError",
            "array_combine(): Argument #1 ($keys) and argument #2 ($values) must have the same number of elements",
            0,
        ));
    }
    let mut combined = PhpArray::new();
    for (key, value) in keys.values().zip(values.values()) {
        combined.insert(Key::from(ops::to_string(key)?), value.clone());
    }
    Ok(combined.into())
}

/// `array_fill_keys()`.
pub fn array_fill_keys(arguments: &[&Value]) -> Outcome {
    let mut filled = PhpArray::new();
    for key in array(arguments, 0).values() {
        filled.insert(
            Key::from(ops::to_string(key)?),
            argument(arguments, 1).clone(),
        );
    }
    Ok(filled.into())
}

/// `array_shift()`: the numbers in the keys start again at 0.
pub fn array_shift(list: &mut Value, _: &[&Value]) -> Outcome {
    let old = array(&[&*list], 0);
    let mut pairs = old.iter();
    let first = pairs.next().map(|(_, value)| value.clone());
    let mut rest = PhpArray::new();
    let mut index = 0;
    for (key, value) in pairs {
        let key = match key {
            Key::Int(_) => {
                index += 1;
                Key::Int(index - 1)
            }
            Key::Str(_) => key.clone(),
        };
        rest.insert(key, value.clone());
    }
    *list = rest.into();
    Ok(first.unwrap_or_default())
}

/// `reset()`, for the value that it gives: the arrays here have no
/// position.
pub fn reset(arguments: &[&Value]) -> Outcome {
    super::current(arguments)
}

/// `end()`, for the value that it gives.
#[expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]
pub fn end(arguments: &[&Value]) -> Outcome {
    let last = array(arguments, 0).values().last().cloned();
    Ok(last.unwrap_or_else(|| false.into()))
}

/// `array_reverse()`, with `$preserve_keys`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]
pub fn array_reverse(arguments: &[&Value]) -> Outcome {
    let keep = argument(arguments, 1).is_truthy();
    let mut reversed = PhpArray::new();
    let given = array(arguments, 0);
    let pairs: Vec<_> = given.iter().collect();
    for (key, value) in pairs.into_iter().rev() {
        if keep || !matches!(key, Key::Int(_)) {
            reversed.insert(key.clone(), value.clone());
        } else {
            let _ = reversed.push(value.clone());
        }
    }
    Ok(reversed.into())
}

/// `sort()` with the flag `SORT_REGULAR` or `SORT_NUMERIC`.
pub fn sort(list: &mut Value, arguments: &[&Value]) -> Outcome {
    let numeric = ops::to_int(argument(arguments, 0)) == SORT_NUMERIC;
    let mut values: Vec<Value> = array(&[&*list], 0).values().cloned().collect();
    values.sort_by(|a, b| {
        if numeric {
            let [a, b] = [a, b].map(|value| ops::add(value, &0.into()).unwrap_or_default());
            ops::compare(&a, &b)
        } else {
            ops::compare(a, b)
        }
    });
    *list = PhpArray::list(values).into();
    Ok(true.into())
}

/// `ksort()` with the flag `SORT_REGULAR`.
pub fn ksort(list: &mut Value, _: &[&Value]) -> Outcome {
    let mut sorted = array(&[&*list], 0);
    sorted.ksort();
    *list = sorted.into();
    Ok(true.into())
}

/// `krsort()` with the flag `SORT_REGULAR`.
pub fn krsort(list: &mut Value, _: &[&Value]) -> Outcome {
    let mut entries: Vec<_> = array(&[&*list], 0)
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    // Equal keys, such as 10 and '1e1', keep their order.
    entries.sort_by(|(a, _), (b, _)| compare_keys(b, a));
    *list = entries.into_iter().collect::<PhpArray>().into();
    Ok(true.into())
}

/// `array_uintersect($a, $b, $compare)`.
pub fn array_uintersect(arguments: &[&Value]) -> Outcome {
    let others = array(arguments, 1);
    let mut common = PhpArray::new();
    for (key, value) in array(arguments, 0).iter() {
        for other in others.values() {
            let order = argument(arguments, 2).run(&[value, other])?;
            if ops::to_int(&order).cmp(&0) == Ordering::Equal {
                common.insert(key.clone(), value.clone());
                break;
            }
        }
    }
    Ok(common.into())
}

/// `array_chunk($array, $length)`.
pub fn array_chunk(arguments: &[&Value]) -> Outcome {
    let length = usize::try_from(ops::to_int(argument(arguments, 1))).unwrap_or(0);
    if length == 0 {
        return Err(Thrown::new(
            "ValueError",
            "array_chunk(): Argument #2 ($length) must be greater than 0",
            0,
        ));
    }
    let values: Vec<Value> = array(arguments, 0).values().cloned().collect();
    let chunks = values
        .chunks(length)
        .map(|chunk| Value::from(PhpArray::list(chunk.iter().cloned())));
    Ok(Value::from(PhpArray::list(chunks)))
}

/// `array_column($array, $column_key)`.
pub fn array_column(arguments: &[&Value]) -> Outcome {
    let column = argument(arguments, 1);
    let mut values = Vec::new();
    for row in array(arguments, 0).values() {
        if row.has_item(column)? {
            values.push(row.item(column)?);
        }
    }
    Ok(PhpArray::list(values).into())
}

/// `array_merge_recursive()` of two arrays.
pub fn array_merge_recursive(arguments: &[&Value]) -> Outcome {
    let [first, second] = [0, 1].map(|index| array(arguments, index));
    let mut merged = PhpArray::new();
    merge(&mut merged, &first);
    merge(&mut merged, &second);
    Ok(merged.into())
}

/// Adds the elements of `source`: those with the same name in one array.
fn merge(target: &mut PhpArray, source: &PhpArray) {
    for (key, value) in source.iter() {
        let (key, value) = (key.clone(), value.clone());
        let place = match &key {
            Key::Int(_) => None,
            Key::Str(_) => target.get_mut(&key),
        };
        match (key, place) {
            (Key::Int(_), _) => append(target, value),
            (key, None) => {
                target.insert(key, value);
            }
            (_, Some(place)) => {
                let mut values = match std::mem::take(place) {
                    Value::Array(values) => values,
                    value => PhpArray::list([value]),
                };
                match value {
                    Value::Array(more) => merge(&mut values, &more),
                    value => append(&mut values, value),
                }
                *place = values.into();
            }
        }
    }
}

/// `$array[] = $value`. PHP stops when the last number is taken.
fn append(target: &mut PhpArray, value: Value) {
    let _ = target.push(value);
}

/// `array_replace()`.
pub fn array_replace(arguments: &[&Value]) -> Outcome {
    let mut result = array(arguments, 0);
    for index in 1..arguments.len() {
        for (key, value) in array(arguments, index).iter() {
            result.insert(key.clone(), value.clone());
        }
    }
    Ok(result.into())
}

/// The elements with new numbers; those with a name keep it.
fn renumbered(pairs: impl Iterator<Item = (Key, Value)>) -> PhpArray {
    let mut index = 0;
    let keyed = pairs.map(|(key, value)| match key {
        Key::Int(_) => {
            index += 1;
            (Key::Int(index - 1), value)
        }
        Key::Str(_) => (key, value),
    });
    keyed.collect()
}

/// `array_splice($array, $offset, $length, $replacement)`: the elements
/// that it removed.
pub fn array_splice(list: &mut Value, arguments: &[&Value]) -> Outcome {
    let elements = array(&[list], 0);
    let (start, end) = super::window(
        elements.len(),
        argument(arguments, 0),
        argument(arguments, 1),
    );
    let added = match arguments.get(2) {
        None => PhpArray::new(),
        Some(Value::Array(values)) => values.clone(),
        Some(value) => PhpArray::list([(*value).clone()]),
    };
    let pairs: Vec<_> = elements
        .iter()
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let added = added.values().map(|value| (Key::Int(0), value.clone()));
    let removed = renumbered(pairs[start..end].iter().cloned());
    let before = pairs[..start].iter().cloned();
    let after = pairs[end..].iter().cloned();
    *list = renumbered(before.chain(added).chain(after)).into();
    Ok(removed.into())
}

/// `is_object()`.
pub fn is_object(arguments: &[&Value]) -> Outcome {
    Ok(argument(arguments, 0).as_object().is_some().into())
}

/// `is_iterable()`.
pub fn is_iterable(arguments: &[&Value]) -> Outcome {
    let value = argument(arguments, 0);
    Ok((value.as_array().is_some() || value.is_a("Traversable")).into())
}

/// `is_numeric()`.
pub fn is_numeric(arguments: &[&Value]) -> Outcome {
    Ok(match argument(arguments, 0) {
        Value::Int(_) | Value::Float(_) => true,
        Value::String(text) => numeric::is_numeric(text.as_bytes()),
        _ => false,
    }
    .into())
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::Value;
    use rstest::rstest;

    use super::array_merge_recursive;
    use crate::{Php, php};

    #[rstest]
    fn arrays_are_merged_as_in_php(#[values(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)] case: i64) {
        let recorded: Value = include_str!("../../tests/data/array_merge.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let case = recorded.item(&case.into()).unwrap();
        let part = |index: i64| case.item(&index.into()).unwrap();

        let merged = array_merge_recursive(&[&part(0), &part(1)]).unwrap();

        assert_eq!(merged, part(2));
    }
}
