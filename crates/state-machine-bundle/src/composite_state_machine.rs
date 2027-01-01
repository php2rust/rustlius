//! `CompositeStateMachine`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/CompositeStateMachine.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Abstraction\StateMachine\CompositeStateMachine";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface"])
        .property("private array $stateMachineAdapters")
        .property("private string $defaultAdapter")
        .property("private array $graphsToAdaptersMapping")
        .method(
            "__construct(\
                 iterable $stateMachineAdapters, string $defaultAdapter, array \
                 $graphsToAdaptersMapping)",
            constructor,
        )
        .method(
            "can(object $subject, string $graphName, string $transition): bool",
            can,
        )
        .method(
            "apply(\
                 object $subject, string $graphName, string $transition, array $context = []): \
                 void",
            apply,
        )
        .method(
            "getEnabledTransitions(object $subject, string $graphName): array",
            get_enabled_transitions,
        )
        .method(
            "getTransitionFromState(\
                 object $subject, string $graphName, string $fromState): ?string",
            get_transition_from_state,
        )
        .method(
            "getTransitionToState(object $subject, string $graphName, string $toState): ?string",
            get_transition_to_state,
        )
        .method(
            "private getStateMachineAdapter(string $graphName): StateMachineInterface",
            get_state_machine_adapter,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultAdapter", args[1].clone())?;
    this.set("graphsToAdaptersMapping", args[2].clone())?;
    let state_machine_adapters = &args[0];
    assert::not_empty(&[
        state_machine_adapters,
        &Value::from("At least one state machine adapter should be provided."),
    ])?;
    assert::all_is_instance_of(&[
        state_machine_adapters,
        &Value::from(r"Sylius\Abstraction\StateMachine\StateMachineInterface"),
        &php::sprintf(&[
            &Value::from("All state machine adapters should implement the \"%s\" interface."),
            &Value::from(r"Sylius\Abstraction\StateMachine\StateMachineInterface"),
        ])?,
    ])?;
    this.set(
        "stateMachineAdapters",
        if state_machine_adapters.is_a("Traversable") {
            php::iterator_to_array(&[state_machine_adapters])?
        } else {
            state_machine_adapters.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `can()`.
fn can(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let transition = &args[2];
    this.call("getStateMachineAdapter", &[graph_name])?
        .call("can", &[subject, graph_name, transition])
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let transition = &args[2];
    let context = &args[3];
    this.call("getStateMachineAdapter", &[graph_name])?
        .call("apply", &[subject, graph_name, transition, context])?;
    Ok(Value::Null)
}

/// `getEnabledTransitions()`.
fn get_enabled_transitions(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    this.call("getStateMachineAdapter", &[graph_name])?
        .call("getEnabledTransitions", &[subject, graph_name])
}

/// `getTransitionFromState()`.
fn get_transition_from_state(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let from_state = &args[2];
    this.call("getStateMachineAdapter", &[graph_name])?
        .call("getTransitionFromState", &[subject, graph_name, from_state])
}

/// `getTransitionToState()`.
fn get_transition_to_state(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let to_state = &args[2];
    this.call("getStateMachineAdapter", &[graph_name])?
        .call("getTransitionToState", &[subject, graph_name, to_state])
}

/// `getStateMachineAdapter()`.
fn get_state_machine_adapter(this: &Value, args: &[Value]) -> Outcome {
    let graph_name = &args[0];
    if this.get("graphsToAdaptersMapping")?.has_item(graph_name)? {
        return this
            .get("stateMachineAdapters")?
            .item(&this.get("graphsToAdaptersMapping")?.item(graph_name)?);
    }
    this.get("stateMachineAdapters")?
        .item(&this.get("defaultAdapter")?)
}
