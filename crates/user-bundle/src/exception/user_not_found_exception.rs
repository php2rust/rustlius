//! `UserNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Exception/UserNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Exception\UserNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Webmozart\Assert\InvalidArgumentException")
        .register();
}
