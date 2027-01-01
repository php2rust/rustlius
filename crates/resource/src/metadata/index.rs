//! `Index`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Index.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Index";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Metadata\HttpOperation")
        .implements(&[
            r"Sylius\Resource\Metadata\CollectionOperationInterface",
            r"Sylius\Resource\Metadata\GridAwareOperationInterface",
        ])
        .import(&["Stringable"])
        .property("private ?string $grid")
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
                 null, ?string $formType = null, ?array $formOptions = null, ?string \
                 $eventShortName = null, ?string $notificationMessage = null, \
                 string|Stringable|null $security = null, ?string $securityMessage = null, \
                 ?array $validationContext = null, string|callable|null $twigContextFactory = \
                 null, ?string $redirectToRoute = null, ?array $vars = null, ?string $grid = \
                 null)",
            constructor,
        )
        .getter("getGrid(): ?string", "grid")
        .method("withGrid(string $grid): self", with_grid)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("grid", args[30].clone())?;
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
    let event_short_name = &args[22];
    let notification_message = &args[23];
    let security = &args[24];
    let security_message = &args[25];
    let validation_context = &args[26];
    let twig_context_factory = &args[27];
    let redirect_to_route = &args[28];
    let vars = &args[29];
    this.call_of(
        r"Sylius\Resource\Metadata\HttpOperation",
        "__construct",
        &[
            &match methods.clone() {
                Value::Null => Value::from(php_array!["GET"]),
                value => value,
            },
            path,
            route_name,
            route_prefix,
            route_requirements,
            route_condition,
            template,
            &match short_name.clone() {
                Value::Null => "index".into(),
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
            &Value::Null,
            redirect_to_route,
            &Value::Null,
            vars,
        ],
    )?;
    Ok(Value::Null)
}

/// `withGrid()`.
fn with_grid(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let self_ = php::clone(this)?;
    self_.set("grid", grid.clone())?;
    Ok(self_)
}
