//! `InvalidPaymentRequestPayloadException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Exception/InvalidPaymentRequestPayloadException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Exception\InvalidPaymentRequestPayloadException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 string $message = 'Payload of the payment request is invalid.', int $code = 0, \
                 ?Throwable $previous = null)",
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
