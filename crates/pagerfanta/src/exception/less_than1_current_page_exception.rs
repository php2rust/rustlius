//! `LessThan1CurrentPageException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/LessThan1CurrentPageException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\LessThan1CurrentPageException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\Exception\NotValidCurrentPageException")
        .register();
}
