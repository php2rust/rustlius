//! `SectionCannotBeResolvedException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/SectionResolver/SectionCannotBeResolvedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\SectionResolver\SectionCannotBeResolvedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("RuntimeException").register();
}
