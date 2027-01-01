//! `DefaultPaymentMethodResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Resolver/DefaultPaymentMethodResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Resolver\DefaultPaymentMethodResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Resolver\DefaultPaymentMethodResolverInterface"])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface",
        ])
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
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
fn get_default_payment_method(this: &Value, _: &[Value]) -> Outcome {
    let payment_methods = this
        .get("paymentMethodRepository")?
        .call("findBy", &[&Value::from(php_array!["enabled" => true])])?;
    if !payment_methods.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Payment\Exception\UnresolvedDefaultPaymentMethodException",
            &[],
        )?);
    }
    let payment_method = payment_methods.item(&Value::from(0))?;
    assert::is_instance_of(&[
        &payment_method,
        &Value::from(r"Sylius\Component\Payment\Model\PaymentMethodInterface"),
    ])?;
    Ok(payment_method)
}
