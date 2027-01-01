//! `InvalidArgumentException`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Exception/InvalidArgumentException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Exception\InvalidArgumentException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .implements(&[r"Sylius\Component\Grid\Exception\ExceptionInterface"])
        .register();
}
