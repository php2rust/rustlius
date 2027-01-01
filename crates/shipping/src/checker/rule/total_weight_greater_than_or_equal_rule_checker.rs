//! `TotalWeightGreaterThanOrEqualRuleChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker/Rule/TotalWeightGreaterThanOrEqualRuleChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Shipping\Checker\Rule\TotalWeightGreaterThanOrEqualRuleChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Shipping\Checker\Rule\RuleCheckerInterface"])
        .import(&[r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
        .method(
            "isEligible(ShippingSubjectInterface $subject, array $configuration): bool",
            is_eligible,
        )
        .register();
}

/// `isEligible()`.
fn is_eligible(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let configuration = &args[1];
    Ok(Value::from(!ops::less(
        &subject.call("getShippingWeight", &[])?,
        &configuration.item(&Value::from("weight"))?,
    )))
}
