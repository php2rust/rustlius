//! `OutOfBoundsException`.
//!
//! Upstream: alcohol/iso4217/ISO4217/Exception/OutOfBoundsException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Alcohol\ISO4217\Exception\OutOfBoundsException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("OutOfBoundsException")
        .implements(&[r"Alcohol\ISO4217\Exception"])
        .register();
}
