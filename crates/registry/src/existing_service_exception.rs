//! `ExistingServiceException`.
//!
//! Upstream: sylius/registry/src/ExistingServiceException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Registry\ExistingServiceException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .method("__construct(string $context, string $type)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let type_ = &args[1];
    this.call_of(
        "InvalidArgumentException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("%s of type \"%s\" already exists."),
            context,
            type_,
        ])?],
    )?;
    Ok(Value::Null)
}
