//! `NotifyPayloadProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Processor/NotifyPayloadProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Processor\NotifyPayloadProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Processor\NotifyPayloadProcessorInterface"])
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Normalizer\SymfonyRequestNormalizerInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private SymfonyRequestNormalizerInterface $requestNormalizer")
        .method(
            "__construct(SymfonyRequestNormalizerInterface $requestNormalizer)",
            constructor,
        )
        .method(
            "process(PaymentRequestInterface $paymentRequest, Request $request): void",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestNormalizer", args[0].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let request = &args[1];
    let request_payload = this
        .get("requestNormalizer")?
        .call("normalize", &[request])?;
    let payload = payment_request.call("getPayload", &[])?;
    if php::is_array(&[&payload])?.is_truthy() {
        payment_request.call(
            "setPayload",
            &[&php::array_merge(&[&payload, &request_payload])?],
        )?;
    }
    if payload.is_null() {
        payment_request.call("setPayload", &[&request_payload])?;
    }
    Ok(Value::Null)
}
