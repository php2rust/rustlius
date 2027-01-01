//! `NoPaymentPayResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider/NoPaymentPayResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\OrderPay\Provider\NoPaymentPayResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\OrderPay\Provider\PayResponseProviderInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Resolver\PaymentToPayResolverInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private PaymentToPayResolverInterface $paymentToPayResolver")
        .property("private FinalUrlProviderInterface $orderPayFinalUrlProvider")
        .method(
            "__construct(\
                 PaymentToPayResolverInterface $paymentToPayResolver, FinalUrlProviderInterface \
                 $orderPayFinalUrlProvider)",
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
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentToPayResolver", args[0].clone())?;
    this.set("orderPayFinalUrlProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `getResponse()`.
fn get_response(this: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("orderPayFinalUrlProvider")?
            .call("getUrl", &[&Value::Null])?],
    )
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[1];
    Ok(Value::from(
        this.get("paymentToPayResolver")?
            .call("getPayment", &[order])?
            .is_null(),
    ))
}
