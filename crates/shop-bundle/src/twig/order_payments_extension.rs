//! `OrderPaymentsExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/OrderPaymentsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\OrderPaymentsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface",
        ])
        .property("private PaymentMethodsResolverInterface $paymentMethodsResolver")
        .method(
            "__construct(PaymentMethodsResolverInterface $paymentMethodsResolver)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method(
            "allNewPaymentsCanBePaid(OrderInterface $order): bool",
            all_new_payments_can_be_paid,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodsResolver", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_order_can_be_paid"),
            &Value::from(php_array![this.clone(), "allNewPaymentsCanBePaid"])
        ]
    )?]))
}

/// `allNewPaymentsCanBePaid()`.
fn all_new_payments_can_be_paid(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let new_payments = order.call("getPayments", &[])?.call(
        "filter",
        &[&php::closure(move |args| {
            let payment = &args[0];
            Ok(Value::from(same(
                &payment.call("getState", &[])?,
                &Value::from("new"),
            )))
        })],
    )?;
    if new_payments.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::from(false));
    }
    for (_, payment) in new_payments.pairs()? {
        if same(
            &Value::from(0),
            &php::count(&[&this
                .get("paymentMethodsResolver")?
                .call("getSupportedMethods", &[&payment])?])?,
        ) {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
