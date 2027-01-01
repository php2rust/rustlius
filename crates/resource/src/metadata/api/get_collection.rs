//! `GetCollection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Api/GetCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Api\GetCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Metadata\HttpOperation")
        .implements(&[
            r"Sylius\Resource\Metadata\CollectionOperationInterface",
            r"Sylius\Resource\Metadata\Api\ApiOperationInterface",
        ])
        .import(&["Stringable"])
        .method(
            "__construct(\
                 ?string $path = null, ?string $routeName = null, ?string $routePrefix = null, \
                 ?array $routeRequirements = null, ?string $routeCondition = null, ?string \
                 $template = null, ?string $shortName = null, ?string $name = null, \
                 string|callable|null $provider = null, string|callable|null $processor = null, \
                 string|callable|null $responder = null, string|callable|null $repository = \
                 null, ?string $repositoryMethod = null, ?array $repositoryArguments = null, \
                 ?bool $read = null, ?bool $write = null, ?bool $validate = null, ?bool \
                 $deserialize = null, ?bool $serialize = null, ?string $formType = null, ?array \
                 $formOptions = null, ?array $normalizationContext = null, ?array \
                 $denormalizationContext = null, ?array $validationContext = null, ?string \
                 $eventShortName = null, ?string $notificationMessage = null, \
                 string|Stringable|null $security = null, ?string $securityMessage = null, \
                 ?string $redirectToRoute = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let route_name = &args[1];
    let route_prefix = &args[2];
    let route_requirements = &args[3];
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
    let deserialize = &args[17];
    let serialize = &args[18];
    let form_type = &args[19];
    let form_options = &args[20];
    let normalization_context = &args[21];
    let denormalization_context = &args[22];
    let validation_context = &args[23];
    let event_short_name = &args[24];
    let notification_message = &args[25];
    let security = &args[26];
    let security_message = &args[27];
    let redirect_to_route = &args[28];
    this.call_of(
        r"Sylius\Resource\Metadata\HttpOperation",
        "__construct",
        &[
            &Value::from(php_array!["GET"]),
            path,
            route_name,
            route_prefix,
            route_requirements,
            route_condition,
            template,
            &match short_name.clone() {
                Value::Null => "get_collection".into(),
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
            normalization_context,
            denormalization_context,
            validation_context,
            event_short_name,
            notification_message,
            security,
            security_message,
            &Value::Null,
            &Value::Null,
            redirect_to_route,
        ],
    )?;
    Ok(Value::Null)
}
