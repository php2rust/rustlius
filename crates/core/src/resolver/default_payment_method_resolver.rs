//! `DefaultPaymentMethodResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Resolver/DefaultPaymentMethodResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Resolver\DefaultPaymentMethodResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Resolver\DefaultPaymentMethodResolverInterface"])
        .import(&[
            r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
        ])
        .property("protected PaymentMethodRepositoryInterface $paymentMethodRepository")
        .method(
            "__construct(PaymentMethodRepositoryInterface $paymentMethodRepository)",
            constructor,
        )
        .method(
            "getDefaultPaymentMethod(PaymentInterface $payment): PaymentMethodInterface",
            get_default_payment_method,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getDefaultPaymentMethod()`.
fn get_default_payment_method(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    assert::is_instance_of(&[
        payment,
        &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
    ])?;
    let channel = payment.call("getOrder", &[])?.call("getChannel", &[])?;
    let payment_methods = this
        .get("paymentMethodRepository")?
        .call("findEnabledForChannel", &[&channel])?;
    if !payment_methods.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\UnresolvedDefaultPaymentMethodException",
            &[],
        )?);
    }
    payment_methods.item(&Value::from(0))
}
