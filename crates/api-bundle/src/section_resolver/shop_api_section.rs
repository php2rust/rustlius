//! `ShopApiSection`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver/ShopApiSection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiSection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionInterface"])
        .register();
}
