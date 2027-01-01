//! `DefaultPayloadProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/DefaultPayloadProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\DefaultPayloadProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\DefaultPayloadProviderInterface"])
        .import(&[r"Sylius\Component\Payment\Model\PaymentRequestInterface"])
        .method(
            "getPayload(PaymentRequestInterface $paymentRequest): mixed",
            get_payload,
        )
        .register();
}

/// `getPayload()`.
fn get_payload(_: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    Ok(match payment_request.call("getPayload", &[])? {
        value if value.is_truthy() => value,
        _ => Value::Null,
    })
}
