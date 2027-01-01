//! `ChannelBasedPaymentMethodsResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Resolver/ChannelBasedPaymentMethodsResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Resolver\ChannelBasedPaymentMethodsResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface"])
        .import(&[
            r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Payment\Model\PaymentInterface",
        ])
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
        .method(
            "__construct(PaymentMethodRepositoryInterface $paymentMethodRepository)",
            constructor,
        )
        .method(
            "getSupportedMethods(PaymentInterface $subject): array",
            get_supported_methods,
        )
        .method("supports(PaymentInterface $subject): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSupportedMethods()`.
fn get_supported_methods(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    assert::is_instance_of(&[
        subject,
        &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
    ])?;
    assert::is_true(&[
        &this.call("supports", &[subject])?,
        &Value::from("This payment method is not support by resolver"),
    ])?;
    this.get("paymentMethodRepository")?.call(
        "findEnabledForChannel",
        &[&subject.call("getOrder", &[])?.call("getChannel", &[])?],
    )
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    Ok(Value::from(
        subject.is_a(r"Sylius\Component\Core\Model\PaymentInterface")
            && !subject.call("getOrder", &[])?.is_null()
            && !subject
                .call("getOrder", &[])?
                .call("getChannel", &[])?
                .is_null(),
    ))
}
