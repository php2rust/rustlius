//! `OperationRouteNameFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Factory/RouteName/OperationRouteNameFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\Routing\Factory\RouteName\OperationRouteNameFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Symfony\Routing\Factory\RouteName\OperationRouteNameFactoryInterface",
        ])
        .import(&[r"Sylius\Resource\Metadata\Operation"])
        .method(
            "createRouteName(Operation $operation, ?string $shortName = null): string",
            create_route_name,
        )
        .register();
}

/// `createRouteName()`.
fn create_route_name(_: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let short_name = &args[1];
    let resource = operation.call("getResource", &[])?;
    if resource.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("No resource was found on the operation \"%s\""),
                &match operation.call("getShortName", &[])? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    let section = resource.call("getSection", &[])?;
    let section_prefix = if section.is_truthy() {
        php::concat(&[&section, &Value::from("_")])?
    } else {
        "".into()
    };
    php::sprintf(&[
        &Value::from("%s_%s%s_%s"),
        &match resource.call("getApplicationName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
        &section_prefix,
        &match resource.call("getName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
        &match short_name.clone() {
            Value::Null => match operation.call("getShortName", &[])? {
                Value::Null => "".into(),
                value => value,
            },
            value => value,
        },
    ])
}
