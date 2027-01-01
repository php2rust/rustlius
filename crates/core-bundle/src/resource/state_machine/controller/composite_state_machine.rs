//! `CompositeStateMachine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Resource/StateMachine/Controller/CompositeStateMachine.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Resource\StateMachine\Controller\CompositeStateMachine";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\StateMachineInterface"])
        .import(&[
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private readonly StateMachineInterface $compositeStateMachine")
        .method(
            "__construct(StateMachineInterface $compositeStateMachine)",
            constructor,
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

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("compositeStateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `can()`.
fn can(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    assert::is_true(&[
        &configuration.call("hasStateMachine", &[])?,
        &Value::from("State machine must be configured to apply transition, check your routing."),
    ])?;
    let graph = configuration.call("getStateMachineGraph", &[])?;
    let transition_name = configuration.call("getStateMachineTransition", &[])?;
    this.get("compositeStateMachine")?
        .call("can", &[resource, &graph, &transition_name])
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = &args[1];
    assert::is_true(&[
        &configuration.call("hasStateMachine", &[])?,
        &Value::from("State machine must be configured to apply transition, check your routing."),
    ])?;
    let graph = configuration.call("getStateMachineGraph", &[])?;
    let transition_name = configuration.call("getStateMachineTransition", &[])?;
    this.get("compositeStateMachine")?
        .call("apply", &[resource, &graph, &transition_name])?;
    Ok(Value::Null)
}
