//! `ProductTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Product\Model\ProductTranslationInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\SlugAwareInterface",
        ])
        .property("protected $id")
        .property("protected $name")
        .property("protected $slug")
        .property("protected $description")
        .property("protected $metaKeywords")
        .property("protected $metaDescription")
        .getter("getId()", "id")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getSlug(): ?string", "slug")
        .setter("setSlug(?string $slug): void", "slug")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .getter("getMetaKeywords(): ?string", "metaKeywords")
        .setter(
            "setMetaKeywords(?string $metaKeywords): void",
            "metaKeywords",
        )
        .getter("getMetaDescription(): ?string", "metaDescription")
        .setter(
            "setMetaDescription(?string $metaDescription): void",
            "metaDescription",
        )
        .register();
}
