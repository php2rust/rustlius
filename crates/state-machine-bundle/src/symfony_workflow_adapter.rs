//! `SymfonyWorkflowAdapter`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/SymfonyWorkflowAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Abstraction\StateMachine\SymfonyWorkflowAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface"])
        .import(&[r"Symfony\Component\Workflow\Registry"])
        .property("private Registry $symfonyWorkflowRegistry")
        .method(
            "__construct(Registry $symfonyWorkflowRegistry)",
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
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("symfonyWorkflowRegistry", args[0].clone())?;
    Ok(Value::Null)
}

/// `can()`.
fn can(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let transition = &args[2];
    match php::attempt(|| {
        this.get("symfonyWorkflowRegistry")?
            .call("get", &[subject, graph_name])?
            .call("can", &[subject, transition])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Workflow\Exception\ExceptionInterface"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Abstraction\StateMachine\Exception\StateMachineExecutionException",
                &[
                    &exception.call("getMessage", &[])?,
                    &exception.call("getCode", &[])?,
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let transition = &args[2];
    let context = &args[3];
    match php::attempt(|| {
        this.get("symfonyWorkflowRegistry")?
            .call("get", &[subject, graph_name])?
            .call("apply", &[subject, transition, context])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Workflow\Exception\ExceptionInterface"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Abstraction\StateMachine\Exception\StateMachineExecutionException",
                &[
                    &exception.call("getMessage", &[])?,
                    &exception.call("getCode", &[])?,
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `getEnabledTransitions()`.
fn get_enabled_transitions(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let mut enabled_transitions = Value::Null;
    match php::attempt(|| {
        enabled_transitions = this
            .get("symfonyWorkflowRegistry")?
            .call("get", &[subject, graph_name])?
            .call("getEnabledTransitions", &[subject])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Workflow\Exception\ExceptionInterface"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Abstraction\StateMachine\Exception\StateMachineExecutionException",
                &[
                    &exception.call("getMessage", &[])?,
                    &exception.call("getCode", &[])?,
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    php::array_map(&[
        &php::closure(move |args| {
            let transition = &args[0];
            construct(
                r"Sylius\Abstraction\StateMachine\Transition",
                &[
                    &transition.call("getName", &[])?,
                    &transition.call("getFroms", &[])?,
                    &transition.call("getTos", &[])?,
                ],
            )
        }),
        &enabled_transitions,
    ])
}

/// `getTransitionFromState()`.
fn get_transition_from_state(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let from_state = &args[2];
    for (_, transition) in this
        .call("getEnabledTransitions", &[subject, graph_name])?
        .pairs()?
    {
        if !transition.call("getFroms", &[])?.is_null()
            && php::in_array(&[
                from_state,
                &transition.call("getFroms", &[])?,
                &Value::from(true),
            ])?
            .is_truthy()
        {
            return transition.call("getName", &[]);
        }
    }
    Ok(Value::Null)
}

/// `getTransitionToState()`.
fn get_transition_to_state(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let graph_name = &args[1];
    let to_state = &args[2];
    for (_, transition) in this
        .call("getEnabledTransitions", &[subject, graph_name])?
        .pairs()?
    {
        if !transition.call("getTos", &[])?.is_null()
            && php::in_array(&[
                to_state,
                &transition.call("getTos", &[])?,
                &Value::from(true),
            ])?
            .is_truthy()
        {
            return transition.call("getName", &[]);
        }
    }
    Ok(Value::Null)
}
