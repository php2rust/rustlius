//! `PageRouteGeneratorWrapper`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/RouteGenerator/PageRouteGeneratorWrapper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\RouteGenerator\PageRouteGeneratorWrapper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface"])
        .import(&[r"Pagerfanta\Position\Position"])
        .property("private $decorated")
        .setter("__construct(callable $decorated)", "decorated")
        .method(
            "static wrap(\
                 PositionRouteGeneratorInterface|callable $routeGenerator): \
                 PositionRouteGeneratorInterface",
            wrap,
        )
        .method("__invoke(Position $position): string", invoke)
        .register();
}

/// `wrap()`.
fn wrap(_: &Value, args: &[Value]) -> Outcome {
    let route_generator = &args[0];
    if route_generator.is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface") {
        return Ok(route_generator.clone());
    }
    construct(
        r"Pagerfanta\RouteGenerator\PageRouteGeneratorWrapper",
        &[route_generator],
    )
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    if !position.is_a(r"Pagerfanta\Position\PagePosition") {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The \"%s\" route generator only supports \"%s\" positions, \"%s\" given.",
                ),
                &Value::from(r"Pagerfanta\RouteGenerator\PageRouteGeneratorWrapper"),
                &Value::from(r"Pagerfanta\Position\PagePosition"),
                &php::get_debug_type(&[position])?,
            ])?],
        )?);
    }
    let decorated = this.get("decorated")?;
    decorated.run(&[&position.get("page")?])
}
