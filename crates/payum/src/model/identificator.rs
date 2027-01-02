//! `Identificator`.
//!
//! Upstream: payum/core/Payum/Core/Model/Identificator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\Identificator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Model\Identity")
        .register();
}
