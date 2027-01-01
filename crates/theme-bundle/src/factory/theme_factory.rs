//! `ThemeFactory`.
//!
//! Upstream: sylius/theme-bundle/src/Factory/ThemeFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Factory\ThemeFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Factory\ThemeFactoryInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface"])
        .method("create(string $name, string $path): ThemeInterface", create)
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let path = &args[1];
    construct(r"Sylius\Bundle\ThemeBundle\Model\Theme", &[name, path])
}
