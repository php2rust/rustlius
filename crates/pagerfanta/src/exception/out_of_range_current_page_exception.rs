//! `OutOfRangeCurrentPageException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/OutOfRangeCurrentPageException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\OutOfRangeCurrentPageException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\Exception\NotValidCurrentPageException")
        .register();
}
