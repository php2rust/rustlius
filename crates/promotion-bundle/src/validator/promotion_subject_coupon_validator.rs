//! `PromotionSubjectCouponValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Validator/PromotionSubjectCouponValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Validator\PromotionSubjectCouponValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Promotion\Checker\Eligibility\PromotionEligibilityCheckerInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private PromotionEligibilityCheckerInterface $promotionEligibilityChecker")
        .method(
            "__construct(PromotionEligibilityCheckerInterface $promotionEligibilityChecker)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionEligibilityChecker", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\PromotionBundle\Validator\Constraints\PromotionSubjectCoupon"),
    ])?;
    if !value
        .is_a(r"Sylius\Component\Promotion\Model\PromotionCouponAwarePromotionSubjectInterface")
    {
        return Ok(Value::Null);
    }
    let promotion_coupon = value.call("getPromotionCoupon", &[])?;
    if promotion_coupon.is_null() {
        return Ok(Value::Null);
    }
    if this
        .get("promotionEligibilityChecker")?
        .call(
            "isEligible",
            &[value, &promotion_coupon.call("getPromotion", &[])?],
        )?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("buildViolation", &[&constraint.get("message")?])?
        .call("atPath", &[&Value::from("promotionCoupon")])?
        .call("addViolation", &[])?;
    Ok(Value::Null)
}
