//! `GeneratePromotionCouponHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Promotion/GeneratePromotionCouponHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Promotion\GeneratePromotionCouponHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Bundle\ApiBundle\Command\Promotion\GeneratePromotionCoupon",
            r"Sylius\Component\Core\Repository\PromotionRepositoryInterface",
            r"Sylius\Component\Promotion\Generator\PromotionCouponGeneratorInterface",
        ])
        .property("private PromotionRepositoryInterface $promotionRepository")
        .property("private PromotionCouponGeneratorInterface $promotionCouponGenerator")
        .method(
            "__construct(\
                 PromotionRepositoryInterface $promotionRepository, \
                 PromotionCouponGeneratorInterface $promotionCouponGenerator)",
            constructor,
        )
        .method(
            "__invoke(GeneratePromotionCoupon $generatePromotionCoupon): Collection",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionRepository", args[0].clone())?;
    this.set("promotionCouponGenerator", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let generate_promotion_coupon = &args[0];
    let promotion = this.get("promotionRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => generate_promotion_coupon.call("getPromotionCode", &[])?],
        )],
    )?;
    if promotion.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\PromotionNotFoundException",
            &[&generate_promotion_coupon.call("getPromotionCode", &[])?],
        )?);
    }
    let promotion_coupons = this
        .get("promotionCouponGenerator")?
        .call("generate", &[&promotion, generate_promotion_coupon])?;
    collection::from(&promotion_coupons)
}
