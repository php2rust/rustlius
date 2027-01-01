//! `PromotionRulesEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/PromotionRulesEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\PromotionRulesEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionRuleInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
        ])
        .property("private ServiceRegistryInterface $ruleRegistry")
        .method(
            "__construct(ServiceRegistryInterface $ruleRegistry)",
            constructor,
        )
        .method(
            "isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionInterface $promotion): \
                 bool",
            is_eligible,
        )
        .method(
            "private isEligibleToRule(\
                 PromotionSubjectInterface $subject, PromotionRuleInterface $rule): bool",
            is_eligible_to_rule,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("ruleRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_subject = &args[0];
    let promotion = &args[1];
    if !promotion.call("hasRules", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    for (_, rule) in promotion.call("getRules", &[])?.pairs()? {
        if !this
            .call("isEligibleToRule", &[promotion_subject, &rule])?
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
