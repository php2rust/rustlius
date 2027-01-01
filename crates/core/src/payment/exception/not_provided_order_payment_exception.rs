//! `NotProvidedOrderPaymentException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/Exception/NotProvidedOrderPaymentException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Payment\Exception\NotProvidedOrderPaymentException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        "Exception",
        "__construct",
        &[&Value::from("Order payment could not be provided!")],
    )?;
    Ok(Value::Null)
}
