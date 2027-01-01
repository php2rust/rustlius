//! `HookDebugCommentRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Renderer/Debug/HookDebugCommentRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Renderer\Debug\HookDebugCommentRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\TwigHooks\Hook\Renderer\HookRendererInterface",
            r"Sylius\TwigHooks\Debug\DebugAwareRendererInterface",
        ])
        .import(&[r"Sylius\TwigHooks\Hook\Renderer\HookRendererInterface"])
        .property("private readonly HookRendererInterface $innerRenderer")
        .method(
            "__construct(HookRendererInterface $innerRenderer)",
            constructor,
        )
        .method(
            "render(array $hookNames, array $hookContext = []): string",
            render,
        )
        .method(
            "private getDebugComment(\
                 string|array $hooksNames, array $hookContext, string $format): string",
            get_debug_comment,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("innerRenderer", args[0].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let hook_names = &args[0];
    let hook_context = &args[1];
    let mut rendered_parts = Value::from(PhpArray::new());
    php::assign(
        &mut rendered_parts,
        &[None],
        this.call(
            "getDebugComment",
            &[
                hook_names,
                hook_context,
                &Value::from("%s BEGIN HOOK | name: \"%s\" %s"),
            ],
        )?,
    )?;
    php::assign(
        &mut rendered_parts,
        &[None],
        php::trim(&[&this
            .get("innerRenderer")?
            .call("render", &[hook_names, hook_context])?])?,
    )?;
    php::assign(
        &mut rendered_parts,
        &[None],
        this.call(
            "getDebugComment",
            &[
                hook_names,
                hook_context,
                &Value::from("%s  END HOOK  | name: \"%s\" %s"),
            ],
        )?,
    )?;
    php::implode(&[&Value::from("\n"), &rendered_parts])
}

/// `getDebugComment()`.
fn get_debug_comment(_: &Value, args: &[Value]) -> Outcome {
    let hooks_names = &args[0];
    let hook_context = &args[1];
    let format = &args[2];
    let comment_prefix = match hook_context.item(&Value::from("_debug_prefix"))? {
        Value::Null => "<!--".into(),
        value => value,
    };
    let comment_suffix = match hook_context.item(&Value::from("_debug_suffix"))? {
        Value::Null => "-->".into(),
        value => value,
    };
    php::sprintf(&[
        format,
        &comment_prefix,
        &if php::is_string(&[hooks_names])?.is_truthy() {
            hooks_names.clone()
        } else {
            php::implode(&[&Value::from(", "), hooks_names])?
        },
        &comment_suffix,
    ])
}
