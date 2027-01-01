//! `NotValidResultCountException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/NotValidResultCountException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\NotValidResultCountException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\Exception\RuntimeException")
        .register();
}
