//! `GetCurrency`.
//!
//! Upstream: payum/core/Payum/Core/Request/GetCurrency.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\GetCurrency";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("$code")
        .property("$name")
        .property("$alpha3")
        .property("$numeric")
        .property("$exp")
        .property("$country")
        .setter("__construct($code)", "code")
        .register();
}
