//! `LogicException`.
//!
//! Upstream: liip/imagine-bundle/Exception/LogicException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Exception\LogicException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("LogicException")
        .implements(&[r"Liip\ImagineBundle\Exception\ExceptionInterface"])
        .register();
}
