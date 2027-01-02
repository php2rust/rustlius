//! `RouteFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Routing/RouteFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Routing\RouteFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Routing\RouteFactoryInterface"])
        .import(&[
            r"Symfony\Component\Routing\Route",
            r"Symfony\Component\Routing\RouteCollection",
        ])
        .method(
            "createRouteCollection(): RouteCollection",
            create_route_collection,
        )
        .method(
            "createRoute(\
                 string $path, array $defaults = [], array $requirements = [], array $options = \
                 [], string $host = '', array $schemes = [], array $methods = [], string \
                 $condition = ''): Route",
            create_route,
        )
        .register();
}

/// `createRouteCollection()`.
fn create_route_collection(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Symfony\Component\Routing\RouteCollection", &[])
}

/// `createRoute()`.
fn create_route(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let defaults = &args[1];
    let requirements = &args[2];
    let options = &args[3];
    let host = &args[4];
    let schemes = &args[5];
    let methods = &args[6];
    let condition = &args[7];
    construct(
        r"Symfony\Component\Routing\Route",
        &[
            path,
            defaults,
            requirements,
            options,
            host,
            schemes,
            methods,
            condition,
        ],
    )
}
