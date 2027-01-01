//! `CartNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Context/CartNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Context\CartNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Exception"])
        .method(
            "__construct(?string $message = null, ?Exception $previousException = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous_exception = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &match message.clone() {
                Value::Null => "Sylius was not able to figure out the current cart.".into(),
                value => value,
            },
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}
