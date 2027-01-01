//! `ActivePromotionsProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Provider/ActivePromotionsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Provider\ActivePromotionsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Provider\PreQualifiedPromotionsProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Component\Promotion\Repository\PromotionRepositoryInterface",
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
fn get_promotions(this: &Value, _: &[Value]) -> Outcome {
    this.get("promotionRepository")?.call("findActive", &[])
}
