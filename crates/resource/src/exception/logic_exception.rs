//! `LogicException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/LogicException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\LogicException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("LogicException")
        .implements(&[r"Sylius\Resource\Exception\ExceptionInterface"])
        .register();
}
