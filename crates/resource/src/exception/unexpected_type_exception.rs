//! `UnexpectedTypeException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/UnexpectedTypeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\UnexpectedTypeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\InvalidArgumentException")
        .method("__construct($value, string $expectedType)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let expected_type = &args[1];
    this.call_of(
        r"Sylius\Resource\Exception\InvalidArgumentException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("Expected argument of type \"%s\", \"%s\" given."),
            expected_type,
            &php::get_debug_type(&[value])?,
        ])?],
    )?;
    Ok(Value::Null)
}
