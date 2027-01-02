//! `RaceConditionException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/RaceConditionException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\RaceConditionException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\UpdateHandlingException")
        .method(r"__construct(?\Exception $previous = null)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let previous = &args[0];
    this.call_of(
        r"Sylius\Resource\Exception\UpdateHandlingException",
        "__construct",
        &[
            &Value::from("Operated entity was previously modified."),
            &Value::from("race_condition_error"),
            &Value::from(409),
            &if previous.is_null() {
                Value::from(0)
            } else {
                php::intval(&previous.call("getCode", &[])?)
            },
            previous,
        ],
    )?;
    Ok(Value::Null)
}
