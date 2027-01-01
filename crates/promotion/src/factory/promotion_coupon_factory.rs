//! `PromotionCouponFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Factory/PromotionCouponFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Factory\PromotionCouponFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Factory\PromotionCouponFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionCouponInterface",
            r"Sylius\Component\Promotion\Model\PromotionInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("createNew(): PromotionCouponInterface", create_new)
        .method(
            "createForPromotion(PromotionInterface $promotion): PromotionCouponInterface",
            create_for_promotion,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createForPromotion()`.
fn create_for_promotion(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    assert::is_true(&[
        &promotion.call("isCouponBased", &[])?,
        &php::sprintf(&[
            &Value::from("Promotion with name %s is not coupon based."),
            &promotion.call("getName", &[])?,
        ])?,
    ])?;
    let coupon = this.get("factory")?.call("createNew", &[])?;
    coupon.call("setPromotion", &[promotion])?;
    Ok(coupon)
}
