//! `DefaultContextProvider`.
//!
//! Upstream: sylius/twig-hooks/src/Provider/DefaultContextProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Provider\DefaultContextProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Provider\ContextProviderInterface"])
        .import(&[r"Sylius\TwigHooks\Hookable\AbstractHookable"])
        .method(
            "provide(AbstractHookable $hookable, array $hookContext): array",
            provide,
        )
        .register();
}

/// `provide()`.
fn provide(_: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let hook_context = &args[1];
    php::array_merge(&[hook_context, &hookable.get("context")?])
}
