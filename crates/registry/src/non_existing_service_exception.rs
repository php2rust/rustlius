//! `NonExistingServiceException`.
//!
//! Upstream: sylius/registry/src/NonExistingServiceException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Registry\NonExistingServiceException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .method(
            "__construct(string $context, string $type, array $existingServices)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let type_ = &args[1];
    let existing_services = &args[2];
    this.call_of(
        "InvalidArgumentException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("%s service \"%s\" does not exist, available %s services: \"%s\""),
            &php::ucfirst(&[context])?,
            type_,
            context,
            &php::implode(&[&Value::from("\", \""), existing_services])?,
        ])?],
    )?;
    Ok(Value::Null)
}
