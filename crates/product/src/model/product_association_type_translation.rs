//! `ProductAssociationTypeTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductAssociationTypeTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductAssociationTypeTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Product\Model\ProductAssociationTypeTranslationInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $name")
        .getter("getId()", "id")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .register();
}
