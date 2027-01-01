//! `UnexpectedValueException`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Exception/UnexpectedValueException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Exception\UnexpectedValueException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("UnexpectedValueException")
        .implements(&[r"Sylius\Component\Grid\Exception\ExceptionInterface"])
        .register();
}
