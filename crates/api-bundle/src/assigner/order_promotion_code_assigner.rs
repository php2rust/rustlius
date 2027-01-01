//! `OrderPromotionCodeAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Assigner/OrderPromotionCodeAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Assigner\OrderPromotionCodeAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Assigner\OrderPromotionCodeAssignerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
            r"Sylius\Component\Promotion\Repository\PromotionCouponRepositoryInterface",
        ])
        .property("private PromotionCouponRepositoryInterface $promotionCouponRepository")
        .property("private OrderProcessorInterface $orderProcessor")
        .method(
            "__construct(\
                 PromotionCouponRepositoryInterface $promotionCouponRepository, \
                 OrderProcessorInterface $orderProcessor)",
            constructor,
        )
        .method(
            "assign(OrderInterface $cart, ?string $couponCode = null): OrderInterface",
            assign,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionCouponRepository", args[0].clone())?;
    this.set("orderProcessor", args[1].clone())?;
    Ok(Value::Null)
}

/// `assign()`.
fn assign(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let coupon_code = &args[1];
    let promotion_coupon = if coupon_code.is_null() {
        Value::Null
    } else {
        this.get("promotionCouponRepository")?.call(
            "findOneBy",
            &[&Value::from(php_array!["code" => coupon_code.clone()])],
        )?
    };
    if !coupon_code.is_null() && promotion_coupon.is_null() {
        return Ok(cart.clone());
    }
    cart.call("setPromotionCoupon", &[&promotion_coupon])?;
    this.get("orderProcessor")?.call("process", &[cart])?;
    Ok(cart.clone())
}
