//! `DomainException`.
//!
//! Upstream: alcohol/iso4217/ISO4217/Exception/DomainException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Alcohol\ISO4217\Exception\DomainException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("DomainException")
        .implements(&[r"Alcohol\ISO4217\Exception"])
        .register();
}
