//! `CatalogPromotionTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/CatalogPromotionTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\CatalogPromotionTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Promotion\Model\CatalogPromotionTranslationInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected ?string $label = null")
        .property("protected ?string $description = null")
        .getter("getId()", "id")
        .getter("getLabel(): ?string", "label")
        .setter("setLabel(?string $label): void", "label")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .register();
}
