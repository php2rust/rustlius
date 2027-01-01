//! `ActionGroup`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Builder/ActionGroup/ActionGroup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroupInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\Action\ActionInterface"])
        .property("private string $name")
        .property("private array $actions = []")
        .setter("private __construct(string $name)", "name")
        .method(
            "static create(string $name, ActionInterface ...$actions): ActionGroupInterface",
            create,
        )
        .getter("getName(): string", "name")
        .method(
            "addAction(ActionInterface $action): ActionGroupInterface",
            add_action,
        )
        .method(
            "removeAction(string $name): ActionGroupInterface",
            remove_action,
        )
        .method("toArray(): array", to_array)
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let actions = php::rest(args, 1);
    let action_group = construct(
        r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroup",
        &[name],
    )?;
    for (_, action) in actions.pairs()? {
        action_group.call("addAction", &[&action])?;
    }
    Ok(action_group)
}

/// `addAction()`.
fn add_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    this.assign_item(
        "actions",
        &[Some(action.call("getName", &[])?)],
        action.clone(),
    )?;
    Ok(this.clone())
}

/// `removeAction()`.
fn remove_action(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.unset_item("actions", name)?;
    Ok(this.clone())
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    if !ops::less(&Value::from(0), &php::count(&[&this.get("actions")?])?) {
        return Ok(Value::from(PhpArray::new()));
    }
    let mut output = Value::from(PhpArray::new());
    for (name, action) in this.get("actions")?.pairs()? {
        php::assign(
            &mut output,
            &[Some(name.clone())],
            action.call("toArray", &[])?,
        )?;
    }
    Ok(output)
}
