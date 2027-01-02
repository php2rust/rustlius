//! `CaptureCommandProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandProvider/CaptureCommandProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\CommandProvider\CaptureCommandProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PaymentBundle\CommandProvider\PaymentRequestCommandProviderInterface",
        ])
        .import(&[r"Sylius\Component\Payment\Model\PaymentRequestInterface"])
        .method(
            "supports(PaymentRequestInterface $paymentRequest): bool",
            supports,
        )
        .method(
            "provide(PaymentRequestInterface $paymentRequest): object",
            provide,
        )
        .register();
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    Ok(Value::from(same(
        &payment_request.call("getAction", &[])?,
        &Value::from("capture"),
    )))
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    construct(
        r"Sylius\Bundle\PayumBundle\PaymentRequest\Command\CapturePaymentRequest",
        &[&payment_request.call("getId", &[])?],
    )
}
