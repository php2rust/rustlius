//! `UndefinedBuildException`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Exception/UndefinedBuildException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Exception\UndefinedBuildException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .register();
}
