//! `ProductOptionValueTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductOptionValueTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductOptionValueTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Product\Model\ProductOptionValueTranslationInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $value")
        .getter("getId()", "id")
        .getter("getValue(): ?string", "value")
        .setter("setValue(?string $value): void", "value")
        .register();
}
