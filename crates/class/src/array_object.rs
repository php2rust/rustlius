//! `ArrayObject`, which classes of the shop and of its libraries extend.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::PhpObject;
use php2rs_compatibility_tools::value::object::is_instance;
use symfony_type_info::class_table;

use crate::prelude::*;

/// The name of the class.
pub const CLASS: &str = "ArrayObject";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            "IteratorAggregate",
            "Traversable",
            "ArrayAccess",
            "Serializable",
            "Countable",
        ])
        .property("private $__storage = []")
        .property("private $__flags = 0")
        .property("private $__iteratorClass = 'ArrayIterator'")
        .method(
            "__construct(array|object $array = [], int $flags = 0, \
                 string $iteratorClass = 'ArrayIterator')",
            constructor,
        )
        .method("offsetExists(mixed $key)", offset_exists)
        .method("offsetGet(mixed $key)", |this, args| {
            inner(this)?.item(&args[0])
        })
        .method("offsetSet(mixed $key, mixed $value)", offset_set)
        .method("offsetUnset(mixed $key)", offset_unset)
        .method("append(mixed $value)", |this, args| {
            this.call("offsetSet", &[&Value::Null, &args[0]])
        })
        .method("getArrayCopy()", |this, _| php::to_array(&inner(this)?))
        .method("count()", |this, _| {
            php::count(&[&php::to_array(&inner(this)?)?])
        })
        .method("getFlags()", |this, _| this.get("__flags"))
        .method("getIterator()", |this, _| {
            let class = this.get("__iteratorClass")?.text()?;
            construct(&class, &[&php::to_array(&inner(this)?)?])
        })
        .method("exchangeArray(array|object $array)", exchange_array)
        .register();
}

/// If the class of the object has its own `offsetExists()`; `None` for an object that is not an
/// `ArrayObject`.
pub(crate) fn has_own_offset_exists(object: &dyn PhpObject) -> Option<bool> {
    is_instance(object, CLASS).then(|| {
        class_table::method(object.class(), "offsetExists")
            .is_some_and(|method| method.class != CLASS)
    })
}

/// The array, or the object that the constructor got in its place.
fn inner(this: &Value) -> Outcome {
    this.get("__storage")
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("__storage", args[0].clone())?;
    this.set("__flags", args[1].clone())?;
    this.set("__iteratorClass", args[2].clone())?;
    Ok(Value::Null)
}

/// `offsetExists()`: also an element that is null.
fn offset_exists(this: &Value, args: &[Value]) -> Outcome {
    php::array_key_exists(&[&args[0], &php::to_array(&inner(this)?)?])
}

/// `offsetSet()`; the key null adds an element at the end.
fn offset_set(this: &Value, args: &[Value]) -> Outcome {
    let mut inner = inner(this)?;
    let key = (!args[0].is_null()).then(|| args[0].clone());
    php::assign(&mut inner, &[key], args[1].clone())?;
    this.set("__storage", inner)?;
    Ok(Value::Null)
}

/// `offsetUnset()`.
fn offset_unset(this: &Value, args: &[Value]) -> Outcome {
    let mut inner = inner(this)?;
    php::unset(&mut inner, &args[0])?;
    this.set("__storage", inner)?;
    Ok(Value::Null)
}

/// `exchangeArray()`: the elements before it.
fn exchange_array(this: &Value, args: &[Value]) -> Outcome {
    let before = this.call("getArrayCopy", &[])?;
    this.set("__storage", args[0].clone())?;
    Ok(before)
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use crate::same;

    /// One step of `oracle/record_array_object.php`.
    fn step(object: &Value, name: &str, key: &Value, value: &Value) -> Outcome {
        let set = |key: Option<&Value>, value: &Value| {
            php::assign(&mut object.clone(), &[key.cloned()], value.clone())?;
            Ok(value.clone())
        };
        match name {
            "get" => object.item(key),
            "isset" => Ok(object.has_item(key)?.into()),
            "empty" => {
                let is_empty = !object.has_item(key)? || !object.item(key)?.is_truthy();
                Ok(is_empty.into())
            }
            "exists" => object.call("offsetExists", &[key]),
            "set" => set(Some(key), value),
            "push" => set(None, key),
            "append" => object.call("append", &[key]),
            "unset" => {
                php::unset(&mut object.clone(), key)?;
                Ok(Value::Null)
            }
            "count" => php::count(&[object]),
            "copy" => object.call("getArrayCopy", &[]),
            "exchange" => object.call("exchangeArray", &[key]),
            _ => Ok(name.into()),
        }
    }

    #[test]
    fn an_array_object_does_what_it_does_in_php() {
        super::declare();
        Class::new("Loud")
            .extends(super::CLASS)
            .method("offsetSet(mixed $key, mixed $value): void", |this, args| {
                let value = match &args[1] {
                    value @ Value::String(_) => php::strtoupper(&[value])?,
                    value => value.clone(),
                };
                this.call_of(super::CLASS, "offsetSet", &[&args[0], &value])
            })
            .register();
        let recorded: Value = include_str!("../tests/data/array_object.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let field = |record: &Value, name: &str| record.item(&name.into()).unwrap();
        let mut differences = Vec::new();
        let mut made: Option<(String, Value)> = None;
        for (_, record) in recorded.pairs().unwrap() {
            let class = field(&record, "class").text().unwrap();
            if made.as_ref().is_none_or(|(name, _)| *name != class) {
                let start = php_array!["a" => 1, "n" => Value::Null];
                let object = construct(&class, &[&start.into()]).unwrap();
                made = Some((class.clone(), object));
            }
            let object = &made.as_ref().unwrap().1;
            let parts = field(&record, "step");
            let part = |index: i64| parts.item(&index.into()).unwrap_or_default();

            let result = step(object, &part(0).text().unwrap(), &part(1), &part(2)).unwrap();
            let elements = object.pairs().unwrap().into_iter();
            let elements = elements.map(|(key, value)| php_array![key, value].into());
            let elements = Value::from(PhpArray::list(elements));

            if !same(&result, &field(&record, "result"))
                || !same(&elements, &field(&record, "elements"))
            {
                differences.push((class, parts, result, elements));
            }
        }
        assert!(differences.is_empty(), "{differences:?}");
    }
}
