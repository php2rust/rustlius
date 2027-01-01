//! `AppliedCouponEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Checker/AppliedCouponEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Checker\AppliedCouponEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\ApiBundle\Checker\AppliedCouponEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Core\Model\OrderInterface", r"Sylius\Component\Core\Model\PromotionCouponInterface", r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponEligibilityCheckerInterface", r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface"])
.property("private PromotionEligibilityCheckerInterface $promotionChecker")
.property("private PromotionCouponEligibilityCheckerInterface $promotionCouponChecker")
.method("__construct(\
                 PromotionEligibilityCheckerInterface $promotionChecker, \
                 PromotionCouponEligibilityCheckerInterface $promotionCouponChecker)", constructor)
.method("isEligible(?PromotionCouponInterface $promotionCoupon, OrderInterface $cart): bool", is_eligible)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionChecker", args[0].clone())?;
    this.set("promotionCouponChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_coupon = &args[0];
    let cart = &args[1];
    if promotion_coupon.is_null() {
        return Ok(Value::from(false));
    }
    let promotion = promotion_coupon.call("getPromotion", &[])?;
    if !promotion
        .call("getChannels", &[])?
        .call("contains", &[&cart.call("getChannel", &[])?])?
        .is_truthy()
    {
        return Ok(Value::from(false));
    }
    if !this
        .get("promotionCouponChecker")?
        .call("isEligible", &[cart, promotion_coupon])?
        .is_truthy()
    {
        return Ok(Value::from(false));
    }
    if !this
        .get("promotionChecker")?
        .call(
            "isEligible",
            &[cart, &promotion_coupon.call("getPromotion", &[])?],
        )?
        .is_truthy()
    {
        return Ok(Value::from(false));
    }
    Ok(Value::from(true))
}
