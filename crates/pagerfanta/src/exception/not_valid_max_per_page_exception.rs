//! `NotValidMaxPerPageException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/NotValidMaxPerPageException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\NotValidMaxPerPageException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\Exception\InvalidArgumentException")
        .register();
}
