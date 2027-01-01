//! `PaymentRequestPayResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/PaymentRequestPayResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\OrderPay\Provider\PaymentRequestPayResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\OrderPay\Provider\PayResponseProviderInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Resolver\PaymentToPayResolverInterface",
            r"Sylius\Bundle\PaymentBundle\Checker\FinalizedPaymentRequestCheckerInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\DefaultActionProviderInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\DefaultPayloadProviderInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Payment\Factory\PaymentRequestFactoryInterface",
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentRequestFactoryInterface $paymentRequestFactory")
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private DefaultActionProviderInterface $defaultActionProvider")
        .property("private DefaultPayloadProviderInterface $defaultPayloadProvider")
        .property("private FinalizedPaymentRequestCheckerInterface $finalizedPaymentRequestChecker")
        .property("private PaymentToPayResolverInterface $paymentToPayResolver")
        .property("private UrlProviderInterface $paymentRequestPayUrlProvider")
        .method(
            "__construct(\
                 PaymentRequestFactoryInterface $paymentRequestFactory, \
                 PaymentRequestRepositoryInterface $paymentRequestRepository, \
                 DefaultActionProviderInterface $defaultActionProvider, \
                 DefaultPayloadProviderInterface $defaultPayloadProvider, \
                 FinalizedPaymentRequestCheckerInterface $finalizedPaymentRequestChecker, \
                 PaymentToPayResolverInterface $paymentToPayResolver, UrlProviderInterface \
                 $paymentRequestPayUrlProvider)",
            constructor,
        )
        .method(
            "getResponse(Request $request, OrderInterface $order): Response",
            get_response,
        )
        .method(
            "supports(Request $request, OrderInterface $order): bool",
            supports,
        )
        .method(
            "private getPaymentRequest(\
                 PaymentInterface $payment, PaymentMethodInterface $paymentMethod): \
                 PaymentRequestInterface",
            get_payment_request,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentRequestFactory", args[0].clone())?;
    this.set("paymentRequestRepository", args[1].clone())?;
    this.set("defaultActionProvider", args[2].clone())?;
    this.set("defaultPayloadProvider", args[3].clone())?;
    this.set("finalizedPaymentRequestChecker", args[4].clone())?;
    this.set("paymentToPayResolver", args[5].clone())?;
    this.set("paymentRequestPayUrlProvider", args[6].clone())?;
    Ok(Value::Null)
}

/// `getResponse()`.
fn get_response(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[1];
    let payment = this
        .get("paymentToPayResolver")?
        .call("getPayment", &[order])?;
    assert::not_null(&[
        &payment,
        &php::sprintf(&[
            &Value::from("Order (id %s) must have last payment in state \"new\"."),
            &order.call("getId", &[])?,
        ])?,
    ])?;
    let payment_method = payment.call("getMethod", &[])?;
    assert::not_null(&[
        &payment_method,
        &php::sprintf(&[
            &Value::from("Payment (id %s) must have payment method."),
            &payment.call("getId", &[])?,
        ])?,
    ])?;
    let payment_request = this.call("getPaymentRequest", &[&payment, &payment_method])?;
    if payment_request.call("getHash", &[])?.is_null() {
        this.get("paymentRequestRepository")?
            .call("add", &[&payment_request])?;
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("paymentRequestPayUrlProvider")?
            .call("getUrl", &[&payment_request])?],
    )
}

/// `supports()`.
fn supports(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}

/// `getPaymentRequest()`.
fn get_payment_request(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let payment_method = &args[1];
    let payment_request = this
        .get("paymentRequestFactory")?
        .call("create", &[payment, payment_method])?;
    let action = this
        .get("defaultActionProvider")?
        .call("getAction", &[&payment_request])?;
    payment_request.call("setAction", &[&action])?;
    let existing_payment_request = this.get("paymentRequestRepository")?.call(
        "findOneByActionPaymentAndMethod",
        &[&action, payment, payment_method],
    )?;
    if existing_payment_request.is_null()
        || this
            .get("finalizedPaymentRequestChecker")?
            .call("isFinal", &[&existing_payment_request])?
            .is_truthy()
    {
        payment_request.call(
            "setPayload",
            &[&this
                .get("defaultPayloadProvider")?
                .call("getPayload", &[&payment_request])?],
        )?;
        return Ok(payment_request);
    }
    Ok(existing_payment_request)
}
