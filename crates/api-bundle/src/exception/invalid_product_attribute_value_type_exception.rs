//! `InvalidProductAttributeValueTypeException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/InvalidProductAttributeValueTypeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Exception\InvalidProductAttributeValueTypeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $message = 'The value of attribute has an invalid type.', int $code = \
                 0, ?Throwable $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let code = &args[1];
    let previous = &args[2];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[message, code, previous],
    )?;
    Ok(Value::Null)
}
