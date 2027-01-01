//! `NotLoadableException`.
//!
//! Upstream: liip/imagine-bundle/Exception/Binary/Loader/NotLoadableException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Exception\Binary\Loader\NotLoadableException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Liip\ImagineBundle\Exception\ExceptionInterface"])
        .register();
}
