//! `NoRouteMatchesException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Exception/NoRouteMatchesException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Exception\NoRouteMatchesException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"ApiPlatform\Metadata\Exception\InvalidArgumentException")
        .register();
}
