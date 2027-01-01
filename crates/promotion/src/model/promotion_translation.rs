//! `PromotionTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Model/PromotionTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Model\PromotionTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Promotion\Model\PromotionTranslationInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected ?string $label = null")
        .getter("getId()", "id")
        .getter("getLabel(): ?string", "label")
        .setter("setLabel(?string $label): void", "label")
        .register();
}
