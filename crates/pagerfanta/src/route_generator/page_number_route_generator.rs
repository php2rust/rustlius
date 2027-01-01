//! `PageNumberRouteGenerator`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/RouteGenerator/PageNumberRouteGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\RouteGenerator\PageNumberRouteGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private $routeGenerator")
        .setter(
            "__construct(PositionRouteGeneratorInterface|callable $routeGenerator)",
            "routeGenerator",
        )
        .method("__invoke(int $page): string", invoke)
        .method("route(int $page): string", route)
        .register();
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    this.call("route", &[page])
}

/// `route()`.
fn route(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let route_generator = this.get("routeGenerator")?;
    if !route_generator.is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface") {
        return route_generator.run(&[page]);
    }
    if ops::less(page, &Value::from(1)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\LessThan1CurrentPageException",
            &[],
        )?);
    }
    route_generator.run(&[&construct(r"Pagerfanta\Position\PagePosition", &[page])?])
}
