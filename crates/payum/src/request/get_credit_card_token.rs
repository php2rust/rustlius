//! `GetCreditCardToken`.
//!
//! Upstream: payum/core/Payum/Core/Request/GetCreditCardToken.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\GetCreditCardToken";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Request\Generic")
        .property("$token")
        .register();
}
