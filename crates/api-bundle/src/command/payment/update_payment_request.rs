//! `UpdatePaymentRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Payment/UpdatePaymentRequest.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Payment\UpdatePaymentRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Command\IriToIdentifierConversionAwareInterface"])
        .property("readonly string $hash")
        .property("mixed $payload")
        .method(
            "__construct(string $hash, mixed $payload = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("hash", args[0].clone())?;
    this.set("payload", args[1].clone())?;
    Ok(Value::Null)
}
