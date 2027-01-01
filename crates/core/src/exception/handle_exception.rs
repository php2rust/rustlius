//! `HandleException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Exception/HandleException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Exception\HandleException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Exception"])
        .method(
            "__construct(\
                 string $handlerName, string $message, ?Exception $previousException = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let handler_name = &args[0];
    let message = &args[1];
    let previous_exception = &args[2];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &php::sprintf(&[
                &Value::from("%s was unable to handle this request. %s"),
                handler_name,
                message,
            ])?,
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}
