//! `OutOfBoundsException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/OutOfBoundsException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\OutOfBoundsException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("OutOfBoundsException")
        .implements(&[r"Pagerfanta\Exception\PagerfantaException"])
        .register();
}
