//! `EntrypointNotFoundException`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Exception/EntrypointNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Exception\EntrypointNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .register();
}
