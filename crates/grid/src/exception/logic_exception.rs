//! `LogicException`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Exception/LogicException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Exception\LogicException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("LogicException")
        .implements(&[r"Sylius\Component\Grid\Exception\ExceptionInterface"])
        .register();
}
