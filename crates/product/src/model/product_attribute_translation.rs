//! `ProductAttributeTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductAttributeTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductAttributeTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Attribute\Model\AttributeTranslation")
        .implements(&[r"Sylius\Component\Product\Model\ProductAttributeTranslationInterface"])
        .register();
}
