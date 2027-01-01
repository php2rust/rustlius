//! `OrderPromotionsUsageModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Modifier/OrderPromotionsUsageModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Modifier\OrderPromotionsUsageModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Promotion\Modifier\OrderPromotionsUsageModifierInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\OrderInterface"])
        .method("increment(OrderInterface $order): void", increment)
        .method("decrement(OrderInterface $order): void", decrement)
        .register();
}

/// `increment()`.
fn increment(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, promotion) in order.call("getPromotions", &[])?.pairs()? {
        if !promotion.call("isTrackUsage", &[])?.is_truthy() {
            continue;
        }
        promotion.call("incrementUsed", &[])?;
    }
    let promotion_coupon = order.call("getPromotionCoupon", &[])?;
    if !promotion_coupon.is_null() && promotion_coupon.call("isTrackUsage", &[])?.is_truthy() {
        promotion_coupon.call("incrementUsed", &[])?;
    }
    Ok(Value::Null)
}

/// `decrement()`.
fn decrement(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, promotion) in order.call("getPromotions", &[])?.pairs()? {
        if !promotion.call("isTrackUsage", &[])?.is_truthy() {
            continue;
        }
        promotion.call("decrementUsed", &[])?;
    }
    let promotion_coupon = order.call("getPromotionCoupon", &[])?;
    if promotion_coupon.is_null() {
        return Ok(Value::Null);
    }
    if !promotion_coupon.call("isTrackUsage", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    if same(&Value::from("cancelled"), &order.call("getState", &[])?)
        && !promotion_coupon
            .call("isReusableFromCancelledOrders", &[])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    promotion_coupon.call("decrementUsed", &[])?;
    Ok(Value::Null)
}
