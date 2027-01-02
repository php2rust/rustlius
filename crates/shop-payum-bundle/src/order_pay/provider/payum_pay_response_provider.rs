//! `PayumPayResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/OrderPay/Provider/PayumPayResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\OrderPay\Provider\PayumPayResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\OrderPay\Provider\PayResponseProviderInterface"])
        .import(&[
            r"Payum\Core\Payum",
            r"Payum\Core\Security\TokenInterface",
            r"Sylius\Bundle\CoreBundle\OrderPay\Resolver\PaymentToPayResolverInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\GatewayConfigInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private Payum $payum")
        .property("private PaymentToPayResolverInterface $paymentToPayResolver")
        .property("private readonly ?string $afterPayUrlRoute")
        .property("private readonly array $afterPayUrlParameters")
        .method(
            "__construct(\
                 Payum $payum, PaymentToPayResolverInterface $paymentToPayResolver, ?string \
                 $afterPayUrlRoute = null, array $afterPayUrlParameters = [])",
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
            "private provideTokenBasedOnPayment(PaymentInterface $payment): TokenInterface",
            provide_token_based_on_payment,
        )
        .method(
            "private getGatewayConfigFromPayment(\
                 PaymentInterface $payment): ?GatewayConfigInterface",
            get_gateway_config_from_payment,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payum", args[0].clone())?;
    this.set("paymentToPayResolver", args[1].clone())?;
    this.set("afterPayUrlRoute", args[2].clone())?;
    this.set("afterPayUrlParameters", args[3].clone())?;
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
    let token = this.call("provideTokenBasedOnPayment", &[&payment])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&token.call("getTargetUrl", &[])?],
    )
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[1];
    let payment = this
        .get("paymentToPayResolver")?
        .call("getPayment", &[order])?;
    if payment.is_null() {
        return Ok(Value::from(false));
    }
    let gateway_config = this.call("getGatewayConfigFromPayment", &[&payment])?;
    if gateway_config.is_null() {
        return Ok(Value::from(false));
    }
    if !gateway_config.is_a(r"Sylius\Bundle\PayumBundle\Model\GatewayConfigInterface") {
        return Ok(Value::from(false));
    }
    gateway_config.call("getUsePayum", &[])
}

/// `provideTokenBasedOnPayment()`.
fn provide_token_based_on_payment(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let gateway_config = this.call("getGatewayConfigFromPayment", &[payment])?;
    assert::not_null(&[
        &gateway_config,
        &Value::from("An existing gateway config must exist."),
    ])?;
    let config = gateway_config.call("getConfig", &[])?;
    let token_factory = this.get("payum")?.call("getTokenFactory", &[])?;
    if config.has_item(&Value::from("use_authorize"))?
        && true == config.item(&Value::from("use_authorize"))?.is_truthy()
    {
        return token_factory.call(
            "createAuthorizeToken",
            &[
                &gateway_config.call("getGatewayName", &[])?,
                payment,
                &this.get("afterPayUrlRoute")?,
                &this.get("afterPayUrlParameters")?,
            ],
        );
    }
    token_factory.call(
        "createCaptureToken",
        &[
            &gateway_config.call("getGatewayName", &[])?,
            payment,
            &this.get("afterPayUrlRoute")?,
            &this.get("afterPayUrlParameters")?,
        ],
    )
}

/// `getGatewayConfigFromPayment()`.
fn get_gateway_config_from_payment(_: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    Ok(match payment.call("getMethod", &[])? {
        Value::Null => Value::Null,
        object => object.call("getGatewayConfig", &[])?,
    })
}
