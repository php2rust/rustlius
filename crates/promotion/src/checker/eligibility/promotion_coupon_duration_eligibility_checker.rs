//! `PromotionCouponDurationEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/PromotionCouponDurationEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponDurationEligibilityChecker";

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
    let ends_at = promotion_coupon.call("getExpiresAt", &[])?;
    Ok(Value::from(
        ends_at.is_null() || ops::less(&construct("DateTime", &[])?, &ends_at),
    ))
}
