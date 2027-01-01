//! `PromotionCouponUsageLimitEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/PromotionCouponUsageLimitEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponUsageLimitEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Promotion\Model\PromotionCouponInterface", r"Sylius\Component\Promotion\Model\PromotionSubjectInterface"])
.method("isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionCouponInterface \
                 $promotionCoupon): bool", is_eligible)
.register();
}

/// `isEligible()`.
fn is_eligible(_: &Value, args: &[Value]) -> Outcome {
    let promotion_coupon = &args[1];
    let usage_limit;
    if ({
        usage_limit = promotion_coupon.call("getUsageLimit", &[])?;
        usage_limit.clone()
    })
    .is_null()
        || same(
            &Value::from(false),
            &promotion_coupon.call("isTrackUsage", &[])?,
        )
    {
        return Ok(Value::from(true));
    }
    Ok(Value::from(ops::less(
        &promotion_coupon.call("getUsed", &[])?,
        &usage_limit,
    )))
}
