//! `ArrayObject`.
//!
//! Upstream: payum/core/Payum/Core/Model/ArrayObject.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\ArrayObject";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["ArrayAccess", "IteratorAggregate", "Traversable"])
        .property("protected $details = []")
        .method("offsetExists($offset)", offset_exists)
        .method("offsetGet($offset)", offset_get)
        .method("offsetSet($offset, $value)", offset_set)
        .method("offsetUnset($offset)", offset_unset)
        .method("getIterator()", get_iterator)
        .register();
}

/// `offsetExists()`.
fn offset_exists(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    php::array_key_exists(&[offset, &this.get("details")?])
}

/// `offsetGet()`.
fn offset_get(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    this.get("details")?.item(offset)
}

/// `offsetSet()`.
fn offset_set(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let value = &args[1];
    this.assign_item("details", &[Some(offset.clone())], value.clone())?;
    Ok(Value::Null)
}

/// `offsetUnset()`.
fn offset_unset(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    this.unset_item("details", offset)?;
    Ok(Value::Null)
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    construct("ArrayIterator", &[&this.get("details")?])
}
