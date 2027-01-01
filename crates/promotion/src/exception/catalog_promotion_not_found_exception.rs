//! `CatalogPromotionNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Exception/CatalogPromotionNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Exception\CatalogPromotionNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Routing\Exception\ResourceNotFoundException")
        .register();
}
