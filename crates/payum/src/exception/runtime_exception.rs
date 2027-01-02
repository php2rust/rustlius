//! `RuntimeException`.
//!
//! Upstream: payum/core/Payum/Core/Exception/RuntimeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Exception\RuntimeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Payum\Core\Exception\ExceptionInterface"])
        .register();
}
