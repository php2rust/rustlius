//! `Update`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Update.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Update";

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
                 ?string $routePrefix = null, ?array $routeRequirements = null, ?string \
                 $routeCondition = null, ?string $template = null, ?string $shortName = null, \
                 ?string $name = null, string|callable|null $provider = null, \
                 string|callable|null $processor = null, string|callable|null $responder = \
                 null, string|callable|null $repository = null, ?string $repositoryMethod = \
                 null, ?array $repositoryArguments = null, ?bool $read = null, ?bool $write = \
                 null, ?bool $validate = null, ?bool $deserialize = null, ?bool $serialize = \
                 null, ?string $formType = null, ?array $formOptions = null, ?array \
                 $validationContext = null, ?string $eventShortName = null, ?string \
                 $notificationMessage = null, string|Stringable|null $security = null, ?string \
                 $securityMessage = null, string|callable|null $twigContextFactory = null, \
                 ?string $redirectTo = null, ?string $redirectToRoute = null, ?array \
                 $redirectArguments = null, ?array $vars = null, ?string $stateMachineComponent \
                 = null, ?string $stateMachineTransition = null, ?string $stateMachineGraph = \
                 null)",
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
    this.set("stateMachineComponent", args[32].clone())?;
    this.set("stateMachineTransition", args[33].clone())?;
    this.set("stateMachineGraph", args[34].clone())?;
    let methods = &args[0];
    let path = &args[1];
    let route_name = &args[2];
    let route_prefix = &args[3];
    let route_requirements = &args[4];
    let route_condition = &args[5];
    let template = &args[6];
    let short_name = &args[7];
    let name = &args[8];
    let provider = &args[9];
    let processor = &args[10];
    let responder = &args[11];
    let repository = &args[12];
    let repository_method = &args[13];
    let repository_arguments = &args[14];
    let read = &args[15];
    let write = &args[16];
    let validate = &args[17];
    let deserialize = &args[18];
    let serialize = &args[19];
    let form_type = &args[20];
    let form_options = &args[21];
    let validation_context = &args[22];
    let event_short_name = &args[23];
    let notification_message = &args[24];
    let security = &args[25];
    let security_message = &args[26];
    let twig_context_factory = &args[27];
    let redirect_to = &args[28];
    let redirect_to_route = &args[29];
    let redirect_arguments = &args[30];
    let vars = &args[31];
    this.call_of(
        r"Sylius\Resource\Metadata\HttpOperation",
        "__construct",
        &[
            &match methods.clone() {
                Value::Null => Value::from(php_array!["GET", "PUT", "POST"]),
                value => value,
            },
            path,
            route_name,
            route_prefix,
            route_requirements,
            route_condition,
            template,
            &match short_name.clone() {
                Value::Null => "update".into(),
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
            validate,
            deserialize,
            serialize,
            form_type,
            form_options,
            &Value::Null,
            &Value::Null,
            validation_context,
            event_short_name,
            notification_message,
            security,
            security_message,
            twig_context_factory,
            redirect_to,
            redirect_to_route,
            redirect_arguments,
            vars,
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
