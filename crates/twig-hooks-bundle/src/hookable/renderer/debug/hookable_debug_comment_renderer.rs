//! `HookableDebugCommentRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Renderer/Debug/HookableDebugCommentRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Renderer\Debug\HookableDebugCommentRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface",
            r"Sylius\TwigHooks\Debug\DebugAwareRendererInterface",
        ])
        .import(&[
            r"Sylius\TwigHooks\Hookable\AbstractHookable",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
            r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface",
        ])
        .property("private readonly HookableRendererInterface $innerRenderer")
        .method(
            "__construct(HookableRendererInterface $innerRenderer)",
            constructor,
        )
        .method(
            "render(AbstractHookable $hookable, HookableMetadata $metadata): string",
            render,
        )
        .method(
            "private getDebugComment(\
                 AbstractHookable $hookable, HookableMetadata $metadata, string $format): \
                 string",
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
    let hookable = &args[0];
    let metadata = &args[1];
    let mut rendered_parts = Value::from(PhpArray::new());
    php::assign(
        &mut rendered_parts,
        &[None],
        this.call(
            "getDebugComment",
            &[
                hookable,
                metadata,
                &Value::from(
                    "%s BEGIN HOOKABLE | hook: \"%s\", name: \"%s\", %s: \"%s\", priority: %d %s",
                ),
            ],
        )?,
    )?;
    php::assign(
        &mut rendered_parts,
        &[None],
        php::trim(&[&this
            .get("innerRenderer")?
            .call("render", &[hookable, metadata])?])?,
    )?;
    php::assign(
        &mut rendered_parts,
        &[None],
        this.call(
            "getDebugComment",
            &[
                hookable,
                metadata,
                &Value::from(
                    "%s  END HOOKABLE  | hook: \"%s\", name: \"%s\", %s: \"%s\", priority: %d %s",
                ),
            ],
        )?,
    )?;
    php::implode(&[&Value::from("\n"), &rendered_parts])
}

/// `getDebugComment()`.
fn get_debug_comment(_: &Value, args: &[Value]) -> Outcome {
    let hookable = &args[0];
    let metadata = &args[1];
    let format = &args[2];
    let list = {
        let subject = php::get_class(&[hookable])?;
        if same(
            &subject,
            &Value::from(r"Sylius\TwigHooks\Hookable\HookableTemplate"),
        ) {
            Value::from(php_array!["template", hookable.get("template")?])
        } else if same(
            &subject,
            &Value::from(r"Sylius\TwigHooks\Hookable\HookableComponent"),
        ) {
            Value::from(php_array!["component", hookable.get("component")?])
        } else {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&Value::from("Unsupported hookable type.")],
            )?);
        }
    };
    let target_name = list.item(&Value::from(0))?;
    let target_value = list.item(&Value::from(1))?;
    let comment_prefix = match metadata
        .get("context")?
        .item(&Value::from("_debug_prefix"))?
    {
        Value::Null => "<!--".into(),
        value => value,
    };
    let comment_suffix = match metadata
        .get("context")?
        .item(&Value::from("_debug_suffix"))?
    {
        Value::Null => "-->".into(),
        value => value,
    };
    php::sprintf(&[
        format,
        &comment_prefix,
        &hookable.get("hookName")?,
        &hookable.get("name")?,
        &target_name,
        &target_value,
        &hookable.call("priority", &[])?,
        &comment_suffix,
    ])
}
