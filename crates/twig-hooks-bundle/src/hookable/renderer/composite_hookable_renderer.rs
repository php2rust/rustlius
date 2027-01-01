//! `CompositeHookableRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/CompositeHookableRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Renderer\CompositeHookableRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface"])
        .import(&[
            r"Sylius\TwigHooks\Hookable\AbstractHookable",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
        ])
        .property("private array $renderers = []")
        .method("__construct(iterable $renderers)", constructor)
        .method(
            "render(AbstractHookable $hookable, HookableMetadata $metadata): string",
            render,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let renderers = &args[0];
    for (_, renderer) in renderers.pairs()? {
        if !renderer
            .is_a(r"Sylius\TwigHooks\Hookable\Renderer\SupportableHookableRendererInterface")
        {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Hookable renderer must be an instance of \"%s\"."),
                    &Value::from(
                        r"Sylius\TwigHooks\Hookable\Renderer\SupportableHookableRendererInterface",
                    ),
                ])?],
            )?);
        }
        this.assign_item("renderers", &[None], renderer.clone())?;
    }
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let metadata = &args[1];
    for (_, renderer) in this.get("renderers")?.pairs()? {
        if renderer.call("supports", &[hookable])?.is_truthy() {
            return renderer.call("render", &[hookable, metadata]);
        }
    }
    Err(php::exception(
        r"Sylius\TwigHooks\Hookable\Renderer\Exception\NoSupportedRendererException",
        &[&hookable.get("hookName")?, &hookable.get("name")?],
    )?)
}
