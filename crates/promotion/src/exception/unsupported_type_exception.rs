//! `UnsupportedTypeException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Exception/UnsupportedTypeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Promotion\Exception\UnsupportedTypeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\UnexpectedTypeException")
        .register();
}
