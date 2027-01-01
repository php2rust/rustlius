//! `AddPaymentRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Payment/AddPaymentRequest.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly string $orderTokenValue")
        .property("readonly mixed $paymentId")
        .property("readonly string $paymentMethodCode")
        .property("readonly ?string $action")
        .property("readonly mixed $payload")
        .method(
            "__construct(\
                 string $orderTokenValue, mixed $paymentId, string $paymentMethodCode, ?string \
                 $action = null, mixed $payload = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("paymentId", args[1].clone())?;
    this.set("paymentMethodCode", args[2].clone())?;
    this.set("action", args[3].clone())?;
    this.set("payload", args[4].clone())?;
    Ok(Value::Null)
}
