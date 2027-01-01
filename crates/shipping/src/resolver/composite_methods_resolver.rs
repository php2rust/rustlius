//! `CompositeMethodsResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Resolver/CompositeMethodsResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Resolver\CompositeMethodsResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface"])
        .import(&[
            r"Sylius\Component\Registry\PrioritizedServiceRegistryInterface",
            r"Sylius\Component\Shipping\Model\ShippingSubjectInterface",
        ])
        .property("private PrioritizedServiceRegistryInterface $resolversRegistry")
        .method(
            "__construct(PrioritizedServiceRegistryInterface $resolversRegistry)",
            constructor,
        )
        .method(
            "getSupportedMethods(ShippingSubjectInterface $subject): array",
            get_supported_methods,
        )
        .method(
            "supports(ShippingSubjectInterface $subject): bool",
            supports,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resolversRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSupportedMethods()`.
fn get_supported_methods(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    for (_, resolver) in this.get("resolversRegistry")?.call("all", &[])?.pairs()? {
        if resolver.call("supports", &[subject])?.is_truthy() {
            return resolver.call("getSupportedMethods", &[subject]);
        }
    }
    Ok(Value::from(PhpArray::new()))
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    for (_, resolver) in this.get("resolversRegistry")?.call("all", &[])?.pairs()? {
        if resolver.call("supports", &[subject])?.is_truthy() {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
