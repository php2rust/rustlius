//! `UnsupportedApiException`.
//!
//! Upstream: payum/core/Payum/Core/Exception/UnsupportedApiException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Exception\UnsupportedApiException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Exception\InvalidArgumentException")
        .register();
}
