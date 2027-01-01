//! `RuntimeException`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Exception/RuntimeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Exception\RuntimeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Sylius\Component\Grid\Exception\ExceptionInterface"])
        .register();
}
