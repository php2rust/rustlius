//! `LogicException`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Exception/LogicException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Exception\LogicException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("LogicException")
        .implements(&[r"Pagerfanta\Exception\PagerfantaException"])
        .register();
}
