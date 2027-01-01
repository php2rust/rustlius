//! `OperationStateMachine`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Workflow/OperationStateMachine.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Workflow\OperationStateMachine";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\StateMachine\OperationStateMachineInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Symfony\Component\Workflow\Registry",
        ])
        .property("private ?Registry $registry")
        .method("__construct(?Registry $registry = null)", constructor)
        .method(
            "can(object $data, Operation $operation, Context $context): bool",
            can,
        )
        .method(
            "apply(object $data, Operation $operation, Context $context): void",
            apply,
        )
        .method("private getRegistry(): Registry", get_registry)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    Ok(Value::Null)
}

/// `can()`.
fn can(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    assert::is_instance_of(&[
        operation,
        &Value::from(r"Sylius\Resource\Metadata\StateMachineAwareOperationInterface"),
    ])?;
    let transition = operation.call("getStateMachineTransition", &[])?;
    assert::not_null(&[
        &transition,
        &php::sprintf(&[
            &Value::from("No State machine transition was found on operation \"%s\"."),
            &match operation.call("getName", &[])? {
                Value::Null => "".into(),
                value => value,
            },
        ])?,
    ])?;
    let graph = operation.call("getStateMachineGraph", &[])?;
    this.call("getRegistry", &[])?
        .call("get", &[data, &graph])?
        .call("can", &[data, &transition])
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    assert::is_instance_of(&[
        operation,
        &Value::from(r"Sylius\Resource\Metadata\StateMachineAwareOperationInterface"),
    ])?;
    let transition = operation.call("getStateMachineTransition", &[])?;
    assert::not_null(&[
        &transition,
        &php::sprintf(&[
            &Value::from("No State machine transition was found on operation \"%s\"."),
            &match operation.call("getName", &[])? {
                Value::Null => "".into(),
                value => value,
            },
        ])?,
    ])?;
    let graph = operation.call("getStateMachineGraph", &[])?;
    this.call("getRegistry", &[])?
        .call("get", &[data, &graph])?
        .call("apply", &[data, &transition])?;
    Ok(Value::Null)
}

/// `getRegistry()`.
fn get_registry(this: &Value, _: &[Value]) -> Outcome {
    if this.get("registry")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"state-machine\" if Symfony workflow is not available. \
                 Try running \"composer require symfony/workflow\".",
            )],
        )?);
    }
    this.get("registry")
}
