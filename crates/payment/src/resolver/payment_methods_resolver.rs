//! `PaymentMethodsResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Resolver/PaymentMethodsResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Resolver\PaymentMethodsResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface"])
        .import(&[
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $paymentMethodRepository")
        .method(
            "__construct(RepositoryInterface $paymentMethodRepository)",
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
fn get_supported_methods(this: &Value, _: &[Value]) -> Outcome {
    this.get("paymentMethodRepository")?
        .call("findBy", &[&Value::from(php_array!["enabled" => true])])
}

/// `supports()`.
fn supports(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}
