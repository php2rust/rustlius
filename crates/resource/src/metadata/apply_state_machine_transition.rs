//! `ApplyStateMachineTransition`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/ApplyStateMachineTransition.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\ApplyStateMachineTransition";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Metadata\HttpOperation")
        .implements(&[
            r"Sylius\Resource\Metadata\UpdateOperationInterface",
            r"Sylius\Resource\Metadata\StateMachineAwareOperationInterface",
        ])
        .import(&["Stringable"])
        .property("private ?string $stateMachineComponent")
        .property("private ?string $stateMachineTransition")
        .property("private ?string $stateMachineGraph")
        .method(
            "__construct(\
                 ?array $methods = null, ?string $path = null, ?string $routeName = null, \
                 ?string $routePrefix = null, ?string $routeCondition = null, ?string $template \
                 = null, ?string $shortName = null, ?string $name = null, string|callable|null \
                 $provider = null, string|callable|null $processor = null, string|callable|null \
                 $responder = null, string|callable|null $repository = null, ?string \
                 $repositoryMethod = null, ?array $repositoryArguments = null, ?bool $read = \
                 null, ?bool $write = null, ?bool $validate = null, ?string $formType = null, \
                 ?array $formOptions = null, ?string $eventShortName = null, ?string \
                 $notificationMessage = null, string|Stringable|null $security = null, ?string \
                 $securityMessage = null, ?string $redirectToRoute = null, ?array \
                 $redirectArguments = null, ?string $stateMachineComponent = null, ?string \
                 $stateMachineTransition = null, ?string $stateMachineGraph = null)",
            constructor,
        )
        .getter(
            "getStateMachineComponent(): ?string",
            "stateMachineComponent",
        )
        .method(
            "withStateMachineComponent(?string $stateMachineComponent): self",
            with_state_machine_component,
        )
        .getter(
            "getStateMachineTransition(): ?string",
            "stateMachineTransition",
        )
        .method(
            "withStateMachineTransition(string $stateMachineTransition): self",
            with_state_machine_transition,
        )
        .getter("getStateMachineGraph(): ?string", "stateMachineGraph")
        .method(
            "withStateMachineGraph(string $stateMachineGraph): self",
            with_state_machine_graph,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachineComponent", args[25].clone())?;
    this.set("stateMachineTransition", args[26].clone())?;
    this.set("stateMachineGraph", args[27].clone())?;
    let methods = &args[0];
    let path = &args[1];
    let route_name = &args[2];
    let route_prefix = &args[3];
    let route_condition = &args[4];
    let template = &args[5];
    let short_name = &args[6];
    let name = &args[7];
    let provider = &args[8];
    let processor = &args[9];
    let responder = &args[10];
    let repository = &args[11];
    let repository_method = &args[12];
    let repository_arguments = &args[13];
    let read = &args[14];
    let write = &args[15];
    let validate = &args[16];
    let form_type = &args[17];
    let form_options = &args[18];
    let event_short_name = &args[19];
    let notification_message = &args[20];
    let security = &args[21];
    let security_message = &args[22];
    let redirect_to_route = &args[23];
    let redirect_arguments = &args[24];
    let state_machine_transition = &args[26];
    this.call_of(
        r"Sylius\Resource\Metadata\HttpOperation",
        "__construct",
        &[
            &match methods.clone() {
                Value::Null => Value::from(php_array!["PUT", "PATCH", "POST"]),
                value => value,
            },
            path,
            route_name,
            route_prefix,
            &Value::Null,
            route_condition,
            template,
            &match short_name.clone() {
                Value::Null => match state_machine_transition.clone() {
                    Value::Null => "apply_state_machine_transition".into(),
                    value => value,
                },
                value => value,
            },
            name,
            provider,
            processor,
            responder,
            repository,
            repository_method,
            repository_arguments,
            read,
            write,
            &match validate.clone() {
                Value::Null => Value::from(false),
                value => value,
            },
            &Value::Null,
            &Value::Null,
            form_type,
            form_options,
            &Value::Null,
            &Value::Null,
            &Value::Null,
            event_short_name,
            notification_message,
            security,
            security_message,
            &Value::Null,
            &Value::Null,
            redirect_to_route,
            redirect_arguments,
        ],
    )?;
    Ok(Value::Null)
}

/// `withStateMachineComponent()`.
fn with_state_machine_component(this: &Value, args: &[Value]) -> Outcome {
    let state_machine_component = &args[0];
    let self_ = php::clone(this)?;
    self_.set("stateMachineComponent", state_machine_component.clone())?;
    Ok(self_)
}

/// `withStateMachineTransition()`.
fn with_state_machine_transition(this: &Value, args: &[Value]) -> Outcome {
    let state_machine_transition = &args[0];
    let self_ = php::clone(this)?;
    self_.set("stateMachineTransition", state_machine_transition.clone())?;
    Ok(self_)
}

/// `withStateMachineGraph()`.
fn with_state_machine_graph(this: &Value, args: &[Value]) -> Outcome {
    let state_machine_graph = &args[0];
    let self_ = php::clone(this)?;
    self_.set("stateMachineGraph", state_machine_graph.clone())?;
    Ok(self_)
}
