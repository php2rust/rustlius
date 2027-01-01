//! `ThemeLoadingFailedException`.
//!
//! Upstream: sylius/theme-bundle/src/Loader/ThemeLoadingFailedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Loader\ThemeLoadingFailedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("DomainException").register();
}
