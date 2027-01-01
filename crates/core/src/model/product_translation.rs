//! `ProductTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ProductTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ProductTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Product\Model\ProductTranslation")
        .implements(&[r"Sylius\Component\Core\Model\ProductTranslationInterface"])
        .property("protected $shortDescription")
        .getter("getShortDescription(): ?string", "shortDescription")
        .setter(
            "setShortDescription(?string $shortDescription): void",
            "shortDescription",
        )
        .register();
}
