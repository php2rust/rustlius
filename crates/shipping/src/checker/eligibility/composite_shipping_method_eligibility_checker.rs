//! `CompositeShippingMethodEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker/Eligibility/CompositeShippingMethodEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Shipping\Checker\Eligibility\CompositeShippingMethodEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Shipping\Model\ShippingMethodInterface", r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
.property("private array $eligibilityCheckers")
.method("__construct(array $eligibilityCheckers)", constructor)
.method("isEligible(\
                 ShippingSubjectInterface $shippingSubject, ShippingMethodInterface \
                 $shippingMethod): bool", is_eligible)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let eligibility_checkers = &args[0];
    assert::all_is_instance_of(&[
        eligibility_checkers,
        &Value::from(
            r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface",
        ),
    ])?;
    this.set("eligibilityCheckers", eligibility_checkers.clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let shipping_subject = &args[0];
    let shipping_method = &args[1];
    for (_, eligibility_checker) in this.get("eligibilityCheckers")?.pairs()? {
        if !eligibility_checker
            .call("isEligible", &[shipping_subject, shipping_method])?
            .is_truthy()
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
