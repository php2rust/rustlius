//! `PromotionSubjectCouponEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/PromotionSubjectCouponEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\PromotionSubjectCouponEligibilityChecker";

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
        .property(
            "private PromotionCouponEligibilityCheckerInterface $promotionCouponEligibilityChecker",
        )
        .method(
            "__construct(\
                 PromotionCouponEligibilityCheckerInterface \
                 $promotionCouponEligibilityChecker)",
            constructor,
        )
        .method(
            "isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionInterface $promotion): \
                 bool",
            is_eligible,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionCouponEligibilityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_subject = &args[0];
    let promotion = &args[1];
    if !promotion.call("isCouponBased", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    if !promotion_subject
        .is_a(r"Sylius\Component\Promotion\Model\PromotionCouponAwarePromotionSubjectInterface")
    {
        return Ok(Value::from(false));
    }
    let promotion_coupon = promotion_subject.call("getPromotionCoupon", &[])?;
    if promotion_coupon.is_null() {
        return Ok(Value::from(false));
    }
    if !same(promotion, &promotion_coupon.call("getPromotion", &[])?) {
        return Ok(Value::from(false));
    }
    this.get("promotionCouponEligibilityChecker")?
        .call("isEligible", &[promotion_subject, &promotion_coupon])
}
