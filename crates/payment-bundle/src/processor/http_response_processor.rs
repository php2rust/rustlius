//! `HttpResponseProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Processor/HttpResponseProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Processor\HttpResponseProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Processor\HttpResponseProcessorInterface"])
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncerInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\ServiceProviderAwareProviderInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentRequestAnnouncerInterface $paymentRequestAnnouncer")
        .property("private ServiceProviderAwareProviderInterface $httpResponseProvider")
        .method(
            "__construct(\
                 PaymentRequestAnnouncerInterface $paymentRequestAnnouncer, \
                 ServiceProviderAwareProviderInterface $httpResponseProvider)",
            constructor,
        )
        .method(
            "process(Request $request, PaymentRequestInterface $paymentRequest): ?Response",
            process,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestAnnouncer", args[0].clone())?;
    this.set("httpResponseProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let payment_request = &args[1];
    this.get("paymentRequestAnnouncer")?
        .call("dispatchPaymentRequestCommand", &[payment_request])?;
    if this
        .get("httpResponseProvider")?
        .call("supports", &[request, payment_request])?
        .is_truthy()
    {
        return this
            .get("httpResponseProvider")?
            .call("getResponse", &[request, payment_request]);
    }
    Ok(Value::Null)
}
