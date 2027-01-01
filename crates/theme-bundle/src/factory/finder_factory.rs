//! `FinderFactory`.
//!
//! Upstream: sylius/theme-bundle/src/Factory/FinderFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Factory\FinderFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Factory\FinderFactoryInterface"])
        .import(&[r"Symfony\Component\Finder\Finder"])
        .method("create(): Finder", create)
        .register();
}

/// `create()`.
fn create(_: &Value, _: &[Value]) -> Outcome {
    call_static(r"Symfony\Component\Finder\Finder", "create", &[])
}
