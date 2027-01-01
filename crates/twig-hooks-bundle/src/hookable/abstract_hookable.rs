//! `AbstractHookable`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/AbstractHookable.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\AbstractHookable";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .property("readonly string $id")
        .property("readonly string $hookName")
        .property("readonly string $name")
        .property("readonly array $context")
        .property("readonly array $configuration")
        .property("readonly ?string $condition")
        .property("private readonly ?int $priority")
        .method(
            "__construct(\
                 string $hookName, string $name, array $context = [], array $configuration = \
                 [], ?int $priority = null, ?string $condition = null)",
            constructor,
        )
        .method("priority(): int", priority)
        .method("toArray(): array", |_, _| {
            Err(php::abstract_method(
                r"Sylius\TwigHooks\Hookable\AbstractHookable",
                "toArray",
            ))
        })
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
    this.set(
        "id",
        php::sprintf(&[&Value::from("%s#%s"), hook_name, name])?,
    )?;
    this.set("hookName", hook_name.clone())?;
    this.set("name", name.clone())?;
    this.set("context", context.clone())?;
    this.set("configuration", configuration.clone())?;
    this.set("priority", priority.clone())?;
    this.set("condition", condition.clone())?;
    Ok(Value::Null)
}

/// `priority()`.
fn priority(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("priority")? {
        Value::Null => Value::from(0),
        value => value,
    })
}
