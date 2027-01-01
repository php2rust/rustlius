//! `PromotionUsageLimitEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/PromotionUsageLimitEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\PromotionUsageLimitEligibilityChecker";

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
    let usage_limit;
    if ({
        usage_limit = promotion.call("getUsageLimit", &[])?;
        usage_limit.clone()
    })
    .is_null()
        || same(&Value::from(false), &promotion.call("isTrackUsage", &[])?)
    {
        return Ok(Value::from(true));
    }
    Ok(Value::from(ops::less(
        &promotion.call("getUsed", &[])?,
        &usage_limit,
    )))
}
