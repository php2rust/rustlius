//! `PromotionCouponPerCustomerUsageLimitEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Eligibility/PromotionCouponPerCustomerUsageLimitEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Checker\Eligibility\PromotionCouponPerCustomerUsageLimitEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Promotion\Checker\Eligibility\PromotionCouponEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Core\Repository\OrderRepositoryInterface", r"Sylius\Component\Promotion\Model\PromotionCouponInterface", r"Sylius\Component\Promotion\Model\PromotionSubjectInterface"])
.property("private OrderRepositoryInterface $orderRepository")
.method("__construct(OrderRepositoryInterface $orderRepository)", constructor)
.method("isEligible(\
                 PromotionSubjectInterface $promotionSubject, PromotionCouponInterface \
                 $promotionCoupon): bool", is_eligible)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isEligible()`.
fn is_eligible(this: &Value, args: &[Value]) -> Outcome {
    let promotion_subject = &args[0];
    let promotion_coupon = &args[1];
    if !promotion_subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Ok(Value::from(true));
    }
    if !promotion_coupon.is_a(r"Sylius\Component\Core\Model\PromotionCouponInterface") {
        return Ok(Value::from(true));
    }
    let per_customer_usage_limit = promotion_coupon.call("getPerCustomerUsageLimit", &[])?;
    if per_customer_usage_limit.is_null()
        || same(
            &Value::from(false),
            &promotion_coupon.call("isTrackUsage", &[])?,
        )
    {
        return Ok(Value::from(true));
    }
    let customer = promotion_subject.call("getCustomer", &[])?;
    if !customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface")
        || customer.call("getId", &[])?.is_null()
    {
        return Ok(Value::from(true));
    }
    let placed_orders_number = this.get("orderRepository")?.call(
        "countByCustomerAndCouponSince",
        &[
            &customer,
            promotion_coupon,
            &promotion_coupon.call("getTrackUsageSince", &[])?,
        ],
    )?;
    Ok(Value::from(ops::less(
        &placed_orders_number,
        &per_customer_usage_limit,
    )))
}
