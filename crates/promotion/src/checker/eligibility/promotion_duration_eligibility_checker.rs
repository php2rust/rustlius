//! `PromotionDurationEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/PromotionDurationEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\PromotionDurationEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .method(
            "isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionInterface $promotion): \
                 bool",
            is_eligible,
        )
        .register();
}

/// `isEligible()`.
fn is_eligible(_: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[1];
    let now = construct("DateTime", &[])?;
    let starts_at = promotion.call("getStartsAt", &[])?;
    if !starts_at.is_null() && ops::less(&now, &starts_at) {
        return Ok(Value::from(false));
    }
    let ends_at = promotion.call("getEndsAt", &[])?;
    if !ends_at.is_null() && ops::less(&ends_at, &now) {
        return Ok(Value::from(false));
    }
    Ok(Value::from(true))
}
