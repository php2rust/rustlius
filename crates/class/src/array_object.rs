//! `ArrayObject`, which classes of the shop and of its libraries extend.
//!
//! Upstream: none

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
