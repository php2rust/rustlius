//! `LessThan1MaxPerPageException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/LessThan1MaxPerPageException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\LessThan1MaxPerPageException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\Exception\NotValidMaxPerPageException")
        .register();
}
