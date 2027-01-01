//! `PromotionCouponChannelEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/Eligibility/PromotionCouponChannelEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Checker\Eligibility\PromotionCouponChannelEligibilityChecker";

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
    let promotion_subject = &args[0];
    let promotion_coupon = &args[1];
    assert::is_instance_of(&[
        promotion_subject,
        &Value::from(r"Sylius\Component\Channel\Model\ChannelAwareInterface"),
    ])?;
    let order_channel = promotion_subject.call("getChannel", &[])?;
    assert::not_null(&[&order_channel])?;
    let promotion = promotion_coupon.call("getPromotion", &[])?;
    assert::is_instance_of(&[
        &promotion,
        &Value::from(r"Sylius\Component\Core\Model\PromotionInterface"),
    ])?;
    promotion.call("hasChannel", &[&order_channel])
}
