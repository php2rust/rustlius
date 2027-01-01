//! `PaymentRequestAfterPayResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/PaymentRequestAfterPayResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\OrderPay\Provider\PaymentRequestAfterPayResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Provider\AfterPayResponseProviderInterface",
        ])
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Handler\PaymentStateFlashHandlerInterface",
            r"Sylius\Bundle\PaymentBundle\Processor\HttpResponseProcessorInterface",
            r"Sylius\Component\Payment\Factory\PaymentRequestFactoryInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentRequestFactoryInterface $paymentRequestFactory")
        .property("private HttpResponseProcessorInterface $httpResponseProcessor")
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private PaymentStateFlashHandlerInterface $paymentStateFlashHandler")
        .property("private FinalUrlProviderInterface $orderPayFinalUrlProvider")
        .method(
            "__construct(\
                 PaymentRequestFactoryInterface $paymentRequestFactory, \
                 HttpResponseProcessorInterface $httpResponseProcessor, \
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 PaymentStateFlashHandlerInterface $paymentStateFlashHandler, \
                 FinalUrlProviderInterface $orderPayFinalUrlProvider)",
            constructor,
        )
        .method("getResponse(Request $request): Response", get_response)
        .method("supports(Request $request): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestFactory", args[0].clone())?;
    this.set("httpResponseProcessor", args[1].clone())?;
    this.set("paymentRequestRepository", args[2].clone())?;
    this.set("paymentStateFlashHandler", args[3].clone())?;
    this.set("orderPayFinalUrlProvider", args[4].clone())?;
    Ok(Value::Null)
}

/// `getResponse()`.
fn get_response(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let hash = request
        .get("attributes")?
        .call("getString", &[&Value::from("hash")])?;
    let previous_payment_request = this
        .get("paymentRequestRepository")?
        .call("find", &[&hash])?;
    if previous_payment_request.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("The Payment Request with hash \"%s\" does not exist."),
                &hash,
            ])?],
        )?);
    }
    let payment_request = this
        .get("paymentRequestFactory")?
        .call("createFromPaymentRequest", &[&previous_payment_request])?;
    payment_request.call("setAction", &[&Value::from("status")])?;
    this.get("paymentRequestRepository")?
        .call("add", &[&payment_request])?;
    let response = this
        .get("httpResponseProcessor")?
        .call("process", &[request, &payment_request])?;
    let payment = payment_request.call("getPayment", &[])?;
    this.get("paymentStateFlashHandler")?
        .call("handle", &[request, &payment.call("getState", &[])?])?;
    Ok(match response.clone() {
        Value::Null => construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("orderPayFinalUrlProvider")?
                .call("getUrl", &[&payment])?],
        )?,
        value => value,
    })
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let hash = request
        .get("attributes")?
        .call("get", &[&Value::from("hash")])?;
    Ok(Value::from(
        !hash.is_null() && !same(&Value::from(""), &hash),
    ))
}
