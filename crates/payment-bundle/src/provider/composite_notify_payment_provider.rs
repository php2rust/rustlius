//! `CompositeNotifyPaymentProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Provider/CompositeNotifyPaymentProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Provider\CompositeNotifyPaymentProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PaymentBundle\Provider\NotifyPaymentProviderInterface"])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private iterable $paymentNotifyProviders")
        .method("__construct(iterable $paymentNotifyProviders)", constructor)
        .method(
            "getPayment(\
                 Request $request, PaymentMethodInterface $paymentMethod): PaymentInterface",
            get_payment,
        )
        .method(
            "supports(Request $request, PaymentMethodInterface $paymentMethod): bool",
            supports,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentNotifyProviders", args[0].clone())?;
    assert::all_is_instance_of(&[
        &this.get("paymentNotifyProviders")?,
        &Value::from(r"Sylius\Bundle\PaymentBundle\Provider\NotifyPaymentProviderInterface"),
    ])?;
    Ok(Value::Null)
}

/// `getPayment()`.
fn get_payment(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let payment_method = &args[1];
    for (_, provider) in this.get("paymentNotifyProviders")?.pairs()? {
        if provider
            .call("supports", &[request, payment_method])?
            .is_truthy()
        {
            return provider.call("getPayment", &[request, payment_method]);
        }
    }
    Err(php::exception(
        "LogicException",
        &[&php::sprintf(&[
            &Value::from(
                "No payment notify provider found supporting this request and payment method \
                 (code: %s).",
            ),
            &payment_method.call("getCode", &[])?,
        ])?],
    )?)
}

/// `supports()`.
fn supports(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}
