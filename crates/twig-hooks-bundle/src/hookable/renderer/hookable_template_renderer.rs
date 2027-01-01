//! `HookableTemplateRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/HookableTemplateRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Renderer\HookableTemplateRenderer";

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
            r"Sylius\TwigHooks\Provider\TemplateConfigurationProviderInterface",
            r"Twig\Environment",
        ])
        .property("private readonly Environment $twig")
        .property("private readonly TemplateConfigurationProviderInterface $configurationProvider")
        .method(
            "__construct(\
                 Environment $twig, TemplateConfigurationProviderInterface \
                 $configurationProvider)",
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
    this.set("twig", args[0].clone())?;
    this.set("configurationProvider", args[1].clone())?;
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
                &Value::from(r"Sylius\TwigHooks\Hookable\HookableTemplate"),
                &php::get_class(&[hookable])?,
            ])?],
        )?);
    }
    php::attempt(|| {
        let configuration = this
            .get("configurationProvider")?
            .call("provide", &[hookable, metadata])?;
        let metadata = metadata.call(
            "withConfiguration",
            &[&construct(
                r"Sylius\TwigHooks\Bag\ScalarDataBag",
                &[&configuration],
            )?],
        )?;
        this.get("twig")?.call(
            "render",
            &[
                &hookable.get("template")?,
                &Value::from(php_array!["hookable_metadata" => metadata]),
            ],
        )
    })
    .map_err(|thrown| {
        let class = r"Sylius\TwigHooks\Hookable\Renderer\Exception\HookRenderException";
        if php::is_thrown(&thrown, &[class]) {
            return thrown;
        }
        let exception = php::caught(thrown);
        render_exception(hookable, &exception).unwrap_or_else(|thrown| thrown)
    })
}

/// The exception of a template that did not render.
fn render_exception(hookable: &Value, exception: &Value) -> Outcome<Thrown> {
    php::exception(
        r"Sylius\TwigHooks\Hookable\Renderer\Exception\HookRenderException",
        &[
            &php::sprintf(&[
                &Value::from(
                    "An error occurred during rendering the \"%s\" hook in the \"%s\" hookable. %s",
                ),
                &hookable.get("name")?,
                &hookable.get("hookName")?,
                &exception.call("getMessage", &[])?,
            ])?,
            &Value::Null,
            &Value::Null,
            exception,
        ],
    )
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    php::is_a(&[
        hookable,
        &Value::from(r"Sylius\TwigHooks\Hookable\HookableTemplate"),
        &Value::from(true),
    ])
}
