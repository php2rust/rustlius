//! `LogicException`.
//!
//! Upstream: payum/core/Payum/Core/Exception/LogicException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Exception\LogicException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("LogicException")
        .implements(&[r"Payum\Core\Exception\ExceptionInterface"])
        .register();
}
