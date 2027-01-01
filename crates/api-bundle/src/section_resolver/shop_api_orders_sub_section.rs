//! `ShopApiOrdersSubSection`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver/ShopApiOrdersSubSection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiOrdersSubSection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiSection")
        .register();
}
