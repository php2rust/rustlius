//! `Workflow`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/Workflow.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\Workflow";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\StateMachineInterface"])
        .import(&[
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\Workflow\Registry",
        ])
        .property("private $registry")
        .setter("__construct(Registry $registry)", "registry")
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
    assert::is_true(&[
        &configuration.call("hasStateMachine", &[])?,
        &Value::from("State machine must be configured to apply transition, check your routing."),
    ])?;
    let graph = configuration.call("getStateMachineGraph", &[])?;
    let transition_name = configuration.call("getStateMachineTransition", &[])?;
    this.get("registry")?
        .call("get", &[resource, &graph])?
        .call("can", &[resource, &transition_name])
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
    this.get("registry")?
        .call("get", &[resource, &graph])?
        .call("apply", &[resource, &transition_name])?;
    Ok(Value::Null)
}
