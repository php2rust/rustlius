//! `InvalidCatalogPromotionStateException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Exception/InvalidCatalogPromotionStateException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Promotion\Exception\InvalidCatalogPromotionStateException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("RuntimeException").register();
}
