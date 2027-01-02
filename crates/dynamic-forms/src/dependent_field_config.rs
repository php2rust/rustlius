//! `DependentFieldConfig`: a field, the fields that it depends on and the
//! callback that makes it.
//!
//! Upstream: symfonycasts/dynamic-forms src/DependentFieldConfig.php

use php_class::prelude::*;
use symfony_form::form_events;

use crate::dependent_field;

/// The name of the class.
pub const CLASS: &str = r"Symfonycasts\DynamicForms\DependentFieldConfig";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("public array $callbackExecuted")
        .property("public string $name")
        .property("public array $dependencies")
        .property("public \\Closure $callback")
        .method(
            "__construct(string $name, array $dependencies, \\Closure $callback)",
            constructor,
        )
        .method(
            "isReady(array $availableDependencyData, string $eventName): bool",
            is_ready,
        )
        .method(
            "execute(array $availableDependencyData, string $eventName): DependentField",
            execute,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let executed =
        php_array![form_events::PRE_SET_DATA => false, form_events::POST_SUBMIT => false];
    this.set("callbackExecuted", executed)?;
    this.set("name", args[0].clone())?;
    this.set("dependencies", args[1].clone())?;
    this.set("callback", args[2].clone())?;
    Ok(Value::Null)
}

/// `isReady()`.
fn is_ready(this: &Value, args: &[Value]) -> Outcome {
    let [available, event_name] = args else {
        return Ok(false.into());
    };
    let executed = this.get("callbackExecuted")?;
    if !executed.has_item(event_name)? {
        let message = format!("Invalid event name \"{}\"", event_name.text()?);
        return Err(Thrown::new("InvalidArgumentException", message, 0));
    }
    if executed.item(event_name)?.is_truthy() {
        return Ok(false.into());
    }
    for (_, dependency) in this.get("dependencies")?.pairs()? {
        if !php::array_key_exists(&[&dependency, available])?.is_truthy() {
            return Ok(false.into());
        }
    }
    Ok(true.into())
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let [available, event_name] = args else {
        return Ok(Value::Null);
    };
    let field = construct(dependent_field::CLASS, &[])?;
    this.assign_item("callbackExecuted", &[Some(event_name.clone())], true.into())?;
    let mut arguments = vec![field.clone()];
    for (_, dependency) in this.get("dependencies")?.pairs()? {
        arguments.push(available.item(&dependency)?);
    }
    let callback = this.get("callback")?;
    callback.run(&arguments.iter().collect::<Vec<_>>())?;
    Ok(field)
}
