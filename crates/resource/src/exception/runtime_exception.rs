//! `RuntimeException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/RuntimeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\RuntimeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Sylius\Resource\Exception\ExceptionInterface"])
        .register();
}
