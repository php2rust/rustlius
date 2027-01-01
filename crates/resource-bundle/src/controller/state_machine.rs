//! `StateMachine`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/StateMachine.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\StateMachine";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\StateMachineInterface"])
        .import(&[
            r"SM\Factory\FactoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private FactoryInterface $stateMachineFactory")
        .setter(
            "__construct(FactoryInterface $stateMachineFactory)",
            "stateMachineFactory",
        )
        .method(
            "can(RequestConfiguration $configuration, ResourceInterface $resource): bool",
            can,
        )
        .method(
            "apply(RequestConfiguration $configuration, ResourceInterface $resource): void",
            apply,
        )
        .register();
}

/// `can()`.
fn can(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    if !configuration.call("hasStateMachine", &[])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "State machine must be configured to apply transition, check your routing.",
            )],
        )?);
    }
    let graph = match configuration.call("getStateMachineGraph", &[])? {
        Value::Null => "default".into(),
        value => value,
    };
    let transition = configuration.call("getStateMachineTransition", &[])?;
    this.get("stateMachineFactory")?
        .call("get", &[resource, &graph])?
        .call("can", &[&transition])
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    if !configuration.call("hasStateMachine", &[])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "State machine must be configured to apply transition, check your routing.",
            )],
        )?);
    }
    let graph = match configuration.call("getStateMachineGraph", &[])? {
        Value::Null => "default".into(),
        value => value,
    };
    let transition = configuration.call("getStateMachineTransition", &[])?;
    this.get("stateMachineFactory")?
        .call("get", &[resource, &graph])?
        .call("apply", &[&transition])?;
    Ok(Value::Null)
}
