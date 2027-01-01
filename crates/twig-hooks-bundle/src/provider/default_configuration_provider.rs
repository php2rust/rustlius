//! `DefaultConfigurationProvider`.
//!
//! Upstream: sylius/twig-hooks/src/Provider/DefaultConfigurationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Provider\DefaultConfigurationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Provider\ConfigurationProviderInterface"])
        .import(&[r"Sylius\TwigHooks\Hookable\AbstractHookable"])
        .method("provide(AbstractHookable $hookable): array", provide)
        .register();
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    hookable.get("configuration")
}
