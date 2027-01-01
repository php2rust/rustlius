//! `HookableComponentRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/HookableComponentRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Renderer\HookableComponentRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\TwigHooks\Hookable\Renderer\SupportableHookableRendererInterface",
            r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface",
        ])
        .import(&[
            r"Sylius\TwigHooks\Hookable\AbstractHookable",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
            r"Sylius\TwigHooks\Provider\PropsProviderInterface",
            r"Symfony\UX\TwigComponent\ComponentRendererInterface",
        ])
        .property("private readonly PropsProviderInterface $propsProvider")
        .property("private readonly ComponentRendererInterface $componentRenderer")
        .method(
            "__construct(\
                 PropsProviderInterface $propsProvider, ComponentRendererInterface \
                 $componentRenderer)",
            constructor,
        )
        .method(
            "render(AbstractHookable $hookable, HookableMetadata $metadata): string",
            render,
        )
        .method("supports(AbstractHookable $hookable): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("propsProvider", args[0].clone())?;
    this.set("componentRenderer", args[1].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let metadata = &args[1];
    if !this.call("supports", &[hookable])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Hookable must be the \"%s\", but \"%s\" given."),
                &Value::from(r"Sylius\TwigHooks\Hookable\HookableComponent"),
                &php::get_class(&[hookable])?,
            ])?],
        )?);
    }
    let props = this
        .get("propsProvider")?
        .call("provide", &[hookable, metadata])?;
    this.get("componentRenderer")?.call(
        "createAndRender",
        &[
            &hookable.get("component")?,
            &php::array_merge(&[
                &Value::from(php_array!["hookableMetadata" => metadata.clone()]),
                &php::to_array(&props)?,
            ])?,
        ],
    )
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    php::is_a(&[
        hookable,
        &Value::from(r"Sylius\TwigHooks\Hookable\HookableComponent"),
        &Value::from(true),
    ])
}
