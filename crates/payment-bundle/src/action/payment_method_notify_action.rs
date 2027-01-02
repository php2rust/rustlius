//! `PaymentMethodNotifyAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Action/PaymentMethodNotifyAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Action\PaymentMethodNotifyAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\PaymentBundle\Announcer\PaymentRequestAnnouncerInterface",
            r"Sylius\Bundle\PaymentBundle\Processor\NotifyPayloadProcessorInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\NotifyPaymentProviderInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\NotifyResponseProviderInterface",
            r"Sylius\Component\Payment\Factory\PaymentRequestFactoryInterface",
            r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
        .property("private NotifyPaymentProviderInterface $notifyPaymentProvider")
        .property("private PaymentRequestFactoryInterface $paymentRequestFactory")
        .property("private NotifyPayloadProcessorInterface $notifyPayloadProcessor")
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private PaymentRequestAnnouncerInterface $paymentRequestAnnouncer")
        .property("private NotifyResponseProviderInterface $notifyResponseProvider")
        .method(
            "__construct(\
                 PaymentMethodRepositoryInterface $paymentMethodRepository, \
                 NotifyPaymentProviderInterface $notifyPaymentProvider, \
                 PaymentRequestFactoryInterface $paymentRequestFactory, \
                 NotifyPayloadProcessorInterface $notifyPayloadProcessor, \
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 PaymentRequestAnnouncerInterface $paymentRequestAnnouncer, \
                 NotifyResponseProviderInterface $notifyResponseProvider)",
            constructor,
        )
        .method("__invoke(Request $request, string $code): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    this.set("notifyPaymentProvider", args[1].clone())?;
    this.set("paymentRequestFactory", args[2].clone())?;
    this.set("notifyPayloadProcessor", args[3].clone())?;
    this.set("paymentRequestRepository", args[4].clone())?;
    this.set("paymentRequestAnnouncer", args[5].clone())?;
    this.set("notifyResponseProvider", args[6].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let code = &args[1];
    let payment_method = this.get("paymentMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => code.clone()])],
    )?;
    if payment_method.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("No payment method found with code \"%s\"."),
                code,
            ])?],
        )?);
    }
    let payment = this
        .get("notifyPaymentProvider")?
        .call("getPayment", &[request, &payment_method])?;
    let payment_request = this
        .get("paymentRequestFactory")?
        .call("create", &[&payment, &payment_method])?;
    payment_request.call("setAction", &[&Value::from("notify")])?;
    this.get("notifyPayloadProcessor")?
        .call("process", &[&payment_request, request])?;
    this.get("paymentRequestRepository")?
        .call("add", &[&payment_request])?;
    this.get("paymentRequestAnnouncer")?
        .call("dispatchPaymentRequestCommand", &[&payment_request])?;
    this.get("notifyResponseProvider")?
        .call("provide", &[&payment_request])
}
