//! `PaymentRequestContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Context/PaymentRequestContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\PaymentRequest\Context\PaymentRequestContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PayumBundle\PaymentRequest\Context\PaymentRequestContextInterface",
        ])
        .import(&[r"Sylius\Component\Payment\Model\PaymentRequestInterface"])
        .property("private ?PaymentRequestInterface $paymentRequest = null")
        .method("isEnabled(): bool", is_enabled)
        .setter(
            "enable(PaymentRequestInterface $paymentRequest): void",
            "paymentRequest",
        )
        .getter(
            "getPaymentRequest(): PaymentRequestInterface",
            "paymentRequest",
        )
        .method("disable(): void", disable)
        .register();
}

/// `isEnabled()`.
fn is_enabled(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("paymentRequest")?.is_null()))
}

/// `disable()`.
fn disable(this: &Value, _: &[Value]) -> Outcome {
    this.set("paymentRequest", Value::Null)?;
    Ok(Value::Null)
}
