//! `PaymentMethodCannotBeChangedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/PaymentMethodCannotBeChangedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\PaymentMethodCannotBeChangedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&Value::from("Payment method can not be changed")],
    )?;
    Ok(Value::Null)
}
