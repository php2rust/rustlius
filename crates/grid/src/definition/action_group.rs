//! `ActionGroup`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Definition/ActionGroup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Definition\ActionGroup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $name")
        .property("private $actions = []")
        .setter("private __construct(string $name)", "name")
        .method("static named(string $name): self", named)
        .getter("getName(): string", "name")
        .getter("getActions(): array", "actions")
        .method("addAction(Action $action): void", add_action)
        .method("getAction(string $name): Action", get_action)
        .method("hasAction(string $name): bool", has_action)
        .register();
}

/// `named()`.
fn named(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    construct(r"Sylius\Component\Grid\Definition\ActionGroup", &[name])
}

/// `addAction()`.
fn add_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    let name = action.call("getName", &[])?;
    if this.call("hasAction", &[&name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Action \"%s\" already exists."),
                &name,
            ])?],
        )?);
    }
    this.assign_item("actions", &[Some(name.clone())], action.clone())?;
    Ok(Value::Null)
}

/// `getAction()`.
fn get_action(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.call("hasAction", &[name])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Action \"%s\" does not exist."),
                name,
            ])?],
        )?);
    }
    this.get("actions")?.item(name)
}

/// `hasAction()`.
fn has_action(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(Value::from(this.get("actions")?.has_item(name)?))
}
