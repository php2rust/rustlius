//! `HookableComponent`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/HookableComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\HookableComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\TwigHooks\Hookable\AbstractHookable")
        .property("readonly string $component")
        .property("readonly array $props")
        .method(
            "__construct(\
                 string $hookName, string $name, string $component, array $props = [], array \
                 $context = [], array $configuration = [], ?int $priority = null, ?string \
                 $condition = null)",
            constructor,
        )
        .method("toArray(): array", to_array)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("component", args[2].clone())?;
    this.set("props", args[3].clone())?;
    let hook_name = &args[0];
    let name = &args[1];
    let context = &args[4];
    let configuration = &args[5];
    let priority = &args[6];
    let condition = &args[7];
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
        php_array!["hookName" => this.get("hookName")?, "name" => this.get("name")?, "component" => this.get("component")?, "props" => this.get("props")?, "context" => this.get("context")?, "configuration" => this.get("configuration")?, "condition" => this.get("condition")?, "priority" => this.call("priority", &[])?],
    ))
}
