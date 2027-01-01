//! `StatusHttpResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/Offline/StatusHttpResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\OrderPay\Provider\Offline\StatusHttpResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\HttpResponseProviderInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Provider\FinalUrlProviderInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private FinalUrlProviderInterface $finalUrlProvider")
        .method(
            "__construct(FinalUrlProviderInterface $finalUrlProvider)",
            constructor,
        )
        .method(
            "supports(Request $request, PaymentRequestInterface $paymentRequest): bool",
            supports,
        )
        .method(
            "getResponse(Request $request, PaymentRequestInterface $paymentRequest): Response",
            get_response,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("finalUrlProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[1];
    Ok(Value::from(same(
        &payment_request.call("getAction", &[])?,
        &Value::from("status"),
    )))
}

/// `getResponse()`.
fn get_response(this: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("finalUrlProvider")?
            .call("getUrl", &[&Value::Null])?],
    )
}
