//! `NoHookNameProvidedException`.
//!
//! Upstream: sylius/twig-hooks/src/Twig/Exception/NoHookNameProvidedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Twig\Exception\NoHookNameProvidedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .register();
}
