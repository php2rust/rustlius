//! `PositionRouteGeneratorDecorator`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/RouteGenerator/PositionRouteGeneratorDecorator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\RouteGenerator\PositionRouteGeneratorDecorator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface"])
        .import(&[r"Pagerfanta\Position\Position"])
        .property("private $decorated")
        .setter("__construct(callable $decorated)", "decorated")
        .method("__invoke(Position $position): string", invoke)
        .method("route(Position $position): string", route)
        .register();
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    this.call("route", &[position])
}

/// `route()`.
fn route(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    let decorated = this.get("decorated")?;
    decorated.run(&[position])
}
