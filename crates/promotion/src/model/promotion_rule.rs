//! `PromotionRule`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/PromotionRule.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\PromotionRule";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Model\PromotionRuleInterface",
            r"Sylius\Component\Promotion\Model\ConfigurablePromotionElementInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $type")
        .property("protected $configuration = []")
        .property("protected $promotion")
        .getter("getId()", "id")
        .getter("getType(): ?string", "type")
        .setter("setType(?string $type): void", "type")
        .getter("getConfiguration(): array", "configuration")
        .setter(
            "setConfiguration(array $configuration): void",
            "configuration",
        )
        .getter("getPromotion(): ?PromotionInterface", "promotion")
        .setter(
            "setPromotion(?PromotionInterface $promotion): void",
            "promotion",
        )
        .register();
}
