//! `LessThan1MaxPagesException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/LessThan1MaxPagesException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\LessThan1MaxPagesException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\Exception\NotValidMaxPerPageException")
        .register();
}
