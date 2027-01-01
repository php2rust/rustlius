//! `CustomerNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Exception/CustomerNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Exception\CustomerNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Exception"])
        .method(
            "__construct(?string $message = null, ?Exception $previousException = null)",
            constructor,
        )
        .method("static withEmail(string $email): self", with_email)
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
                value if value.is_truthy() => value,
                _ => "Customer could not be found.".into(),
            },
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}

/// `withEmail()`.
fn with_email(_: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    construct(
        r"Sylius\Component\Core\Exception\CustomerNotFoundException",
        &[&php::sprintf(&[
            &Value::from("Customer with email \"%s\" does not exist."),
            email,
        ])?],
    )
}
