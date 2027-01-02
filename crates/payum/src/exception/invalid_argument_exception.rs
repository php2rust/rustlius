//! `InvalidArgumentException`.
//!
//! Upstream: payum/core/Payum/Core/Exception/InvalidArgumentException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Exception\InvalidArgumentException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .implements(&[r"Payum\Core\Exception\ExceptionInterface"])
        .register();
}
