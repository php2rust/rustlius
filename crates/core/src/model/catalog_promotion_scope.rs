//! `CatalogPromotionScope`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/CatalogPromotionScope.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\CatalogPromotionScope";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Promotion\Model\CatalogPromotionScope")
        .implements(&[r"Sylius\Component\Core\Model\CatalogPromotionScopeInterface"])
        .register();
}
