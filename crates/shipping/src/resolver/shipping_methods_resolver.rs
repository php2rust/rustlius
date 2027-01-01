//! `ShippingMethodsResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Resolver/ShippingMethodsResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface"])
.import(&[r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface", r"Sylius\Component\Shipping\Model\ShippingSubjectInterface", r"Sylius\Component\Shipping\Repository\ShippingMethodRepositoryInterface"])
.property("private ShippingMethodRepositoryInterface $shippingMethodRepository")
.property("private ShippingMethodEligibilityCheckerInterface $eligibilityChecker")
.method("__construct(\
                 ShippingMethodRepositoryInterface $shippingMethodRepository, \
                 ShippingMethodEligibilityCheckerInterface $eligibilityChecker)", constructor)
.method("getSupportedMethods(ShippingSubjectInterface $subject): array", get_supported_methods)
.method("supports(ShippingSubjectInterface $subject): bool", supports)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodRepository", args[0].clone())?;
    this.set("eligibilityChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSupportedMethods()`.
fn get_supported_methods(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let mut methods = Value::from(PhpArray::new());
    for (_, shipping_method) in this
        .get("shippingMethodRepository")?
        .call("findEnabledWithRules", &[])?
        .pairs()?
    {
        if this
            .get("eligibilityChecker")?
            .call("isEligible", &[subject, &shipping_method])?
            .is_truthy()
        {
            php::assign(&mut methods, &[None], shipping_method.clone())?;
        }
    }
    Ok(methods)
}

/// `supports()`.
fn supports(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}
