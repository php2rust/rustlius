//! `BulkDelete`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/BulkDelete.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\BulkDelete";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Metadata\HttpOperation")
        .implements(&[
            r"Sylius\Resource\Metadata\DeleteOperationInterface",
            r"Sylius\Resource\Metadata\BulkOperationInterface",
        ])
        .import(&["Stringable"])
        .method(
            "__construct(\
                 ?array $methods = null, ?string $path = null, ?string $routeName = null, \
                 ?string $routePrefix = null, ?array $routeRequirements = null, ?string \
                 $routeCondition = null, ?string $template = null, ?string $shortName = null, \
                 ?string $name = null, string|callable|null $provider = null, \
                 string|callable|null $processor = null, string|callable|null $responder = \
                 null, string|callable|null $repository = null, ?array $repositoryArguments = \
                 null, ?string $repositoryMethod = null, ?bool $read = null, ?bool $write = \
                 null, ?string $formType = null, ?array $formOptions = null, ?string \
                 $eventShortName = null, ?string $notificationMessage = null, \
                 string|Stringable|null $security = null, ?string $securityMessage = null, \
                 ?string $redirectTo = null, ?string $redirectToRoute = null, ?array \
                 $redirectArguments = null, ?array $vars = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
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
    let repository_arguments = &args[13];
    let repository_method = &args[14];
    let read = &args[15];
    let write = &args[16];
    let form_type = &args[17];
    let form_options = &args[18];
    let event_short_name = &args[19];
    let notification_message = &args[20];
    let security = &args[21];
    let security_message = &args[22];
    let redirect_to = &args[23];
    let redirect_to_route = &args[24];
    let redirect_arguments = &args[25];
    let vars = &args[26];
    this.call_of(
        r"Sylius\Resource\Metadata\HttpOperation",
        "__construct",
        &[
            &match methods.clone() {
                Value::Null => Value::from(php_array!["DELETE", "POST"]),
                value => value,
            },
            path,
            route_name,
            route_prefix,
            route_requirements,
            route_condition,
            template,
            &match short_name.clone() {
                Value::Null => "bulk_delete".into(),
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
            &Value::Null,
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
            redirect_to,
            redirect_to_route,
            redirect_arguments,
            vars,
        ],
    )?;
    Ok(Value::Null)
}
