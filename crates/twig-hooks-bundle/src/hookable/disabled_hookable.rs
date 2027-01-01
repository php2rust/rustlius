//! `DisabledHookable`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/DisabledHookable.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\DisabledHookable";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\TwigHooks\Hookable\AbstractHookable")
        .method(
            "__construct(\
                 string $hookName, string $name, array $context = [], array $configuration = \
                 [], ?int $priority = null, ?string $condition = null)",
            constructor,
        )
        .method("toArray(): array", to_array)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let hook_name = &args[0];
    let name = &args[1];
    let context = &args[2];
    let configuration = &args[3];
    let priority = &args[4];
    let condition = &args[5];
    this.call_of(
        r"Sylius\TwigHooks\Hookable\AbstractHookable",
        "__construct",
        &[hook_name, name, context, configuration, priority, condition],
    )?;
    Ok(Value::Null)
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["hookName" => this.get("hookName")?, "name" => this.get("name")?, "context" => this.get("context")?, "configuration" => this.get("configuration")?, "condition" => this.get("condition")?, "priority" => this.call("priority", &[])?],
    ))
}
