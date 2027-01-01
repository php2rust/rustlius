//! `PaymentRequestPayAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Action/PaymentRequestPayAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Action\PaymentRequestPayAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Provider\UrlProviderInterface",
            r"Sylius\Bundle\PaymentBundle\Processor\HttpResponseProcessorInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private HttpResponseProcessorInterface $httpResponseProcessor")
        .property("private UrlProviderInterface $afterPayUrlProvider")
        .method(
            "__construct(\
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 HttpResponseProcessorInterface $httpResponseProcessor, UrlProviderInterface \
                 $afterPayUrlProvider)",
            constructor,
        )
        .method("__invoke(Request $request, string $hash): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestRepository", args[0].clone())?;
    this.set("httpResponseProcessor", args[1].clone())?;
    this.set("afterPayUrlProvider", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let hash = &args[1];
    let payment_request = this
        .get("paymentRequestRepository")?
        .call("find", &[hash])?;
    if payment_request.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("No payment request found with hash \"%s\"."),
                hash,
            ])?],
        )?);
    }
    let response = this
        .get("httpResponseProcessor")?
        .call("process", &[request, &payment_request])?;
    Ok(match response.clone() {
        Value::Null => construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("afterPayUrlProvider")?
                .call("getUrl", &[&payment_request])?],
        )?,
        value => value,
    })
}
