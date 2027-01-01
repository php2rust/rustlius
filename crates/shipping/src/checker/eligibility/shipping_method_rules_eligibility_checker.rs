//! `ShippingMethodRulesEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker/Eligibility/ShippingMethodRulesEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodRulesEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Registry\ServiceRegistryInterface", r"Sylius\Component\Shipping\Model\ShippingMethodInterface", r"Sylius\Component\Shipping\Model\ShippingMethodRuleInterface", r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
.property("private ServiceRegistryInterface $ruleRegistry")
.method("__construct(ServiceRegistryInterface $ruleRegistry)", constructor)
.method("isEligible(\
                 ShippingSubjectInterface $shippingSubject, ShippingMethodInterface \
                 $shippingMethod): bool", is_eligible)
.method("private isEligibleToRule(\
                 ShippingSubjectInterface $subject, ShippingMethodRuleInterface $rule): bool", is_eligible_to_rule)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ruleRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let shipping_subject = &args[0];
    let shipping_method = &args[1];
    if !shipping_method.call("hasRules", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    for (_, rule) in shipping_method.call("getRules", &[])?.pairs()? {
        if !this
            .call("isEligibleToRule", &[shipping_subject, &rule])?
            .is_truthy()
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}

/// `isEligibleToRule()`.
fn is_eligible_to_rule(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let rule = &args[1];
    let checker = this
        .get("ruleRegistry")?
        .call("get", &[&rule.call("getType", &[])?])?;
    checker.call(
        "isEligible",
        &[subject, &rule.call("getConfiguration", &[])?],
    )
}
