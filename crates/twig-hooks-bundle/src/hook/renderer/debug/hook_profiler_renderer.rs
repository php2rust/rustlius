//! `HookProfilerRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Renderer/Debug/HookProfilerRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Renderer\Debug\HookProfilerRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hook\Renderer\HookRendererInterface"])
        .import(&[
            r"Sylius\TwigHooks\Hook\Renderer\HookRendererInterface",
            r"Sylius\TwigHooks\Profiler\Profile",
            r"Symfony\Component\Stopwatch\Stopwatch",
        ])
        .property("private HookRendererInterface $innerRenderer")
        .property("private ?Profile $profile")
        .property("private ?Stopwatch $stopwatch")
        .method(
            "__construct(\
                 HookRendererInterface $innerRenderer, ?Profile $profile, ?Stopwatch \
                 $stopwatch)",
            constructor,
        )
        .method(
            "render(array $hookNames, array $hookContext = []): string",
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
    let hook_names = &args[0];
    let hook_context = &args[1];
    match this.get("profile")? {
        Value::Null => Value::Null,
        object => object.call("registerHookStart", &[hook_names])?,
    };
    match this.get("stopwatch")? {
        Value::Null => Value::Null,
        object => object.call("start", &[&php::md5(&[&php::serialize(&[hook_names])?])?])?,
    };
    let rendered = this
        .get("innerRenderer")?
        .call("render", &[hook_names, hook_context])?;
    match this.get("profile")? {
        Value::Null => Value::Null,
        object => object.call(
            "registerHookEnd",
            &[&match this.get("stopwatch")? {
                Value::Null => Value::Null,
                object => object
                    .call("stop", &[&php::md5(&[&php::serialize(&[hook_names])?])?])?
                    .call("getDuration", &[])?,
            }],
        )?,
    };
    Ok(rendered)
}
