//! `ShopCustomerAccountSubSection`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/SectionResolver/ShopCustomerAccountSubSection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\SectionResolver\ShopCustomerAccountSubSection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection")
        .register();
}
