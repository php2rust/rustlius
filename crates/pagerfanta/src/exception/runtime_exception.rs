//! `RuntimeException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/RuntimeException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\RuntimeException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Pagerfanta\Exception\PagerfantaException"])
        .register();
}
