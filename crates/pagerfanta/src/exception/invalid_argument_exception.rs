//! `InvalidArgumentException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/InvalidArgumentException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\InvalidArgumentException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .implements(&[r"Pagerfanta\Exception\PagerfantaException"])
        .register();
}
