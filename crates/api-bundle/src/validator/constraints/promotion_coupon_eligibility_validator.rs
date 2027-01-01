//! `PromotionCouponEligibilityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/PromotionCouponEligibilityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\PromotionCouponEligibilityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Bundle\ApiBundle\Checker\AppliedCouponEligibilityCheckerInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Promotion\Repository\PromotionCouponRepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private PromotionCouponRepositoryInterface $promotionCouponRepository")
        .property("private OrderRepositoryInterface $orderRepository")
        .property(
            "private AppliedCouponEligibilityCheckerInterface $appliedCouponEligibilityChecker",
        )
        .method(
            "__construct(\
                 PromotionCouponRepositoryInterface $promotionCouponRepository, \
                 OrderRepositoryInterface $orderRepository, \
                 AppliedCouponEligibilityCheckerInterface $appliedCouponEligibilityChecker)",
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
    this.set("promotionCouponRepository", args[0].clone())?;
    this.set("orderRepository", args[1].clone())?;
    this.set("appliedCouponEligibilityChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\PromotionCouponEligibility"),
    ])?;
    if value.get("couponCode")?.is_null() {
        return Ok(Value::Null);
    }
    let promotion_coupon = this.get("promotionCouponRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => value.get("couponCode")?])],
    )?;
    if !promotion_coupon.is_a(r"Sylius\Component\Core\Model\PromotionCouponInterface") {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("couponCode")])?
            .call("addViolation", &[])?;
        return Ok(Value::Null);
    }
    let cart = this
        .get("orderRepository")?
        .call("findCartByTokenValue", &[&value.get("orderTokenValue")?])?;
    cart.call("setPromotionCoupon", &[&promotion_coupon])?;
    if !this
        .get("appliedCouponEligibilityChecker")?
        .call("isEligible", &[&promotion_coupon, &cart])?
        .is_truthy()
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("couponCode")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}
