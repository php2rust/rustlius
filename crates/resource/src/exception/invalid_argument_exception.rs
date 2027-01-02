//! `InvalidArgumentException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/InvalidArgumentException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\InvalidArgumentException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .implements(&[r"Sylius\Resource\Exception\ExceptionInterface"])
        .register();
}
