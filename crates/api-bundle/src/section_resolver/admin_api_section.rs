//! `AdminApiSection`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver/AdminApiSection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\SectionResolver\AdminApiSection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionInterface"])
        .register();
}
