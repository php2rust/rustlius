//! `UndefinedShippingMethodException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Calculator/UndefinedShippingMethodException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Calculator\UndefinedShippingMethodException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .register();
}
