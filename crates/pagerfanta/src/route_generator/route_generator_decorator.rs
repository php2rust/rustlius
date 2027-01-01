//! `RouteGeneratorDecorator`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/RouteGenerator/RouteGeneratorDecorator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\RouteGenerator\RouteGeneratorDecorator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\RouteGenerator\RouteGeneratorInterface"])
        .property("private $decorated")
        .method("__construct(callable $decorated)", constructor)
        .method("__invoke(int $page): string", invoke)
        .method("route(int $page): string", route)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let decorated = &args[0];
    php::trigger_deprecation(&[
        &Value::from("pagerfanta/core"),
        &Value::from("4.10"),
        &Value::from("The \"%s\" class is deprecated, use \"%s\" instead."),
        &Value::from(r"Pagerfanta\RouteGenerator\RouteGeneratorDecorator"),
        &Value::from(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorDecorator"),
    ])?;
    this.set("decorated", decorated.clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    this.call("route", &[page])
}

/// `route()`.
fn route(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let decorated = this.get("decorated")?;
    decorated.run(&[page])
}
