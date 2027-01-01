//! `NotFoundException`.
//!
//! Upstream: liip/imagine-bundle/Exception/Config/Filter/NotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Exception\Config\Filter\NotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .implements(&[r"Liip\ImagineBundle\Exception\ExceptionInterface"])
        .register();
}
