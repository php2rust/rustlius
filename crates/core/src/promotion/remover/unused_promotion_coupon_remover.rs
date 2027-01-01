//! `UnusedPromotionCouponRemover`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Remover/UnusedPromotionCouponRemover.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Promotion\Remover\UnusedPromotionCouponRemover";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Promotion\Remover\UnusedPromotionCouponRemoverInterface",
        ])
        .import(&[r"Sylius\Component\Core\Model\OrderInterface"])
        .method("remove(OrderInterface $order): void", remove)
        .register();
}

/// `remove()`.
fn remove(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let promotion_coupon = order.call("getPromotionCoupon", &[])?;
    if promotion_coupon.is_null() {
        return Ok(Value::Null);
    }
    let promotion = promotion_coupon.call("getPromotion", &[])?;
    if !promotion.is_null() && order.call("hasPromotion", &[&promotion])?.is_truthy() {
        return Ok(Value::Null);
    }
    order.call("setPromotionCoupon", &[&Value::Null])?;
    Ok(Value::Null)
}
