//! `NonExistingPayumTokenException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Exception/NonExistingPayumTokenException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Exception\NonExistingPayumTokenException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $message = 'Payum token cannot be null.', int $code = 0, ?Throwable \
                 $previous = null)",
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
