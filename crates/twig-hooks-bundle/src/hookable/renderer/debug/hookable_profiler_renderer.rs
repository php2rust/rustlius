//! `HookableProfilerRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/Debug/HookableProfilerRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Renderer\Debug\HookableProfilerRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface"])
        .import(&[
            r"Sylius\TwigHooks\Hookable\AbstractHookable",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
            r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface",
            r"Sylius\TwigHooks\Profiler\Profile",
            r"Symfony\Component\Stopwatch\Stopwatch",
        ])
        .property("private readonly HookableRendererInterface $innerRenderer")
        .property("private readonly ?Profile $profile")
        .property("private readonly ?Stopwatch $stopwatch")
        .method(
            "__construct(\
                 HookableRendererInterface $innerRenderer, ?Profile $profile, ?Stopwatch \
                 $stopwatch)",
            constructor,
        )
        .method(
            "render(AbstractHookable $hookable, HookableMetadata $metadata): string",
            render,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("innerRenderer", args[0].clone())?;
    this.set("profile", args[1].clone())?;
    this.set("stopwatch", args[2].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let metadata = &args[1];
    match this.get("profile")? {
        Value::Null => Value::Null,
        object => object.call("registerHookableRenderStart", &[hookable])?,
    };
    match this.get("stopwatch")? {
        Value::Null => Value::Null,
        object => object.call("start", &[&hookable.get("id")?])?,
    };
    let rendered = this
        .get("innerRenderer")?
        .call("render", &[hookable, metadata])?;
    match this.get("profile")? {
        Value::Null => Value::Null,
        object => object.call(
            "registerHookableRenderEnd",
            &[&match this.get("stopwatch")? {
                Value::Null => Value::Null,
                object => object
                    .call("stop", &[&hookable.get("id")?])?
                    .call("getDuration", &[])?,
            }],
        )?,
    };
    Ok(rendered)
}
