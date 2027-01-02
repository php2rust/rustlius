//! `Cancel`.
//!
//! Upstream: payum/core/Payum/Core/Request/Cancel.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\Cancel";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Request\Generic")
        .register();
}
