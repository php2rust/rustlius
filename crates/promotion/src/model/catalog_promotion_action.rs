//! `CatalogPromotionAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/CatalogPromotionAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\CatalogPromotionAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected ?string $type = null")
        .property("protected array $configuration = []")
        .property("protected ?CatalogPromotionInterface $catalogPromotion = null")
        .getter("getId()", "id")
        .getter("getType(): ?string", "type")
        .setter("setType(?string $type): void", "type")
        .getter("getConfiguration(): array", "configuration")
        .setter(
            "setConfiguration(array $configuration): void",
            "configuration",
        )
        .getter(
            "getCatalogPromotion(): ?CatalogPromotionInterface",
            "catalogPromotion",
        )
        .setter(
            "setCatalogPromotion(?CatalogPromotionInterface $catalogPromotion): void",
            "catalogPromotion",
        )
        .register();
}
