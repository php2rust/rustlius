//! `CapturePaymentRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Command/Offline/CapturePaymentRequest.php

use php_class::prelude::*;

use crate::command::payment_request_hash_aware;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Command\Offline\CapturePaymentRequest";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Command\PaymentRequestHashAwareInterface"])
        .uses(payment_request_hash_aware)
        .property("protected ?string $hash")
        .method("__construct(?string $hash)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("hash", args[0].clone())?;
    Ok(Value::Null)
}
