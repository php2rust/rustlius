//! `NotResolvableException`.
//!
//! Upstream: liip/imagine-bundle/Exception/Imagine/Cache/Resolver/NotResolvableException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Liip\ImagineBundle\Exception\Imagine\Cache\Resolver\NotResolvableException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .implements(&[r"Liip\ImagineBundle\Exception\ExceptionInterface"])
        .register();
}
