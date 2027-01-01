//! `OperationRoutePathFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Routing/Factory/RoutePath/OperationRoutePathFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Symfony\Routing\Factory\RoutePath\OperationRoutePathFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Symfony\Routing\Factory\RoutePath\OperationRoutePathFactoryInterface",
        ])
        .import(&[r"Sylius\Resource\Metadata\Operation"])
        .method(
            "createRoutePath(Operation $operation, string $rootPath): string",
            create_route_path,
        )
        .register();
}

/// `createRoutePath()`.
fn create_route_path(_: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    Err(php::exception(
        "InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from(
                "Impossible to get a default route path for operation \"%s\". Please define a \
                 path.",
            ),
            &match operation.call("getName", &[])? {
                Value::Null => "".into(),
                value => value,
            },
        ])?],
    )?)
}
