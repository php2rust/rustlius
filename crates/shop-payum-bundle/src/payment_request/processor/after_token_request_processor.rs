//! `AfterTokenRequestProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Processor/AfterTokenRequestProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\AfterTokenRequestProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\PayumBundle\PaymentRequest\Processor\AfterTokenRequestProcessorInterface"])
.import(&[r"Payum\Core\Security\TokenInterface", r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncerInterface", r"Sylius\Component\Payment\Factory\PaymentRequestFactoryInterface", r"Sylius\Component\Payment\Model\PaymentRequestInterface", r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface"])
.property("private PaymentRequestFactoryInterface $paymentRequestFactory")
.property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
.property("private PaymentRequestAnnouncerInterface $paymentRequestCommandDispatcher")
.method("__construct(\
                 PaymentRequestFactoryInterface $paymentRequestFactory, \
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 PaymentRequestAnnouncerInterface $paymentRequestCommandDispatcher)", constructor)
.method("process(PaymentRequestInterface $paymentRequest, TokenInterface $token): void", process)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestFactory", args[0].clone())?;
    this.set("paymentRequestRepository", args[1].clone())?;
    this.set("paymentRequestCommandDispatcher", args[2].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let token = &args[1];
    if !same(
        &Value::from("completed"),
        &payment_request.call("getState", &[])?,
    ) {
        return Ok(Value::Null);
    }
    let mut details = payment_request.call("getResponseData", &[])?;
    php::assign(
        &mut details,
        &[Some("after_url".into())],
        token.call("getAfterUrl", &[])?,
    )?;
    payment_request.call("setResponseData", &[&details])?;
    let new_payment_request = this
        .get("paymentRequestFactory")?
        .call("createFromPaymentRequest", &[payment_request])?;
    new_payment_request.call("setAction", &[&Value::from("status")])?;
    this.get("paymentRequestRepository")?
        .call("add", &[&new_payment_request])?;
    this.get("paymentRequestCommandDispatcher")?
        .call("dispatchPaymentRequestCommand", &[&new_payment_request])?;
    Ok(Value::Null)
}
