//! `CompositePromotionCouponEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility/CompositePromotionCouponEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Checker\Eligibility\CompositePromotionCouponEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Promotion\Model\PromotionCouponInterface", r"Sylius\Component\Promotion\Model\PromotionSubjectInterface"])
.property("private array $promotionCouponEligibilityCheckers")
.method("__construct(array $promotionCouponEligibilityCheckers)", constructor)
.method("isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionCouponInterface \
                 $promotionCoupon): bool", is_eligible)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let promotion_coupon_eligibility_checkers = &args[0];
    assert::not_empty(&[promotion_coupon_eligibility_checkers])?;
    assert::all_is_instance_of(&[
        promotion_coupon_eligibility_checkers,
        &Value::from(
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponEligibilityCheckerInterface",
        ),
    ])?;
    this.set(
        "promotionCouponEligibilityCheckers",
        promotion_coupon_eligibility_checkers.clone(),
    )?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_subject = &args[0];
    let promotion_coupon = &args[1];
    for (_, promotion_coupon_eligibility_checker) in
        this.get("promotionCouponEligibilityCheckers")?.pairs()?
    {
        if !promotion_coupon_eligibility_checker
            .call("isEligible", &[promotion_subject, promotion_coupon])?
            .is_truthy()
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
