//! `OperationStateMachine`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/StateMachine/OperationStateMachine.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\StateMachine\OperationStateMachine";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\StateMachine\OperationStateMachineInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .property("private ContainerInterface $locator")
        .method("__construct(ContainerInterface $locator)", constructor)
        .method(
            "can(object $data, Operation $operation, Context $context): bool",
            can,
        )
        .method(
            "apply(object $data, Operation $operation, Context $context): void",
            apply,
        )
        .method(
            "private getStateMachine(Operation $operation): ?OperationStateMachineInterface",
            get_state_machine,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `can()`.
fn can(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let state_machine = this.call("getStateMachine", &[operation])?;
    Ok(
        match match state_machine.clone() {
            Value::Null => Value::Null,
            object => object.call("can", &[data, operation, context])?,
        } {
            Value::Null => Value::from(false),
            value => value,
        },
    )
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let context = &args[2];
    let state_machine = this.call("getStateMachine", &[operation])?;
    match state_machine.clone() {
        Value::Null => Value::Null,
        object => object.call("apply", &[data, operation, context])?,
    };
    Ok(Value::Null)
}

/// `getStateMachine()`.
fn get_state_machine(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    assert::is_instance_of(&[
        operation,
        &Value::from(r"Sylius\Resource\Metadata\StateMachineAwareOperationInterface"),
    ])?;
    let state_machine = operation.call("getStateMachineComponent", &[])?;
    if state_machine.is_null() {
        return Ok(Value::Null);
    }
    if !this
        .get("locator")?
        .call("has", &[&state_machine])?
        .is_truthy()
    {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("State machine \"%s\" not found on operation \"%s\""),
                &state_machine,
                &match operation.call("getName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let state_machine_instance = this.get("locator")?.call("get", &[&state_machine])?;
    assert::is_instance_of(&[
        &state_machine_instance,
        &Value::from(r"Sylius\Resource\StateMachine\OperationStateMachineInterface"),
    ])?;
    Ok(state_machine_instance)
}
