//! `ActivePromotionsByChannelProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ActivePromotionsByChannelProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Provider\ActivePromotionsByChannelProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Provider\PreQualifiedPromotionsProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Repository\PromotionRepositoryInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
        ])
        .property("private PromotionRepositoryInterface $promotionRepository")
        .method(
            "__construct(PromotionRepositoryInterface $promotionRepository)",
            constructor,
        )
        .method(
            "getPromotions(PromotionSubjectInterface $subject): array",
            get_promotions,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getPromotions()`.
fn get_promotions(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    if !subject.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Err(resource::exception::unexpected_type(&[
            subject,
            &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
        ])?);
    }
    let channel = subject.call("getChannel", &[])?;
    if channel.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Order has no channel, but it should.")],
        )?);
    }
    if subject.call("getPromotionCoupon", &[])?.is_null() {
        return this
            .get("promotionRepository")?
            .call("findActiveNonCouponBasedByChannel", &[&channel]);
    }
    this.get("promotionRepository")?
        .call("findActiveByChannel", &[&channel])
}
