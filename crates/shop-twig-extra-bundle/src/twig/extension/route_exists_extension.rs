//! `RouteExistsExtension`.
//!
//! Upstream: sylius/twig-extra/src/Twig/Extension/RouteExistsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigExtra\Twig\Extension\RouteExistsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Symfony\Component\Routing\RouterInterface"])
        .property("private readonly RouterInterface $router")
        .method("__construct(RouterInterface $router)", constructor)
        .method("getFunctions(): array", get_functions)
        .method("routeExists(string $routeName): bool", route_exists)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_route_exists"),
            &php::bound(this, "routeExists")
        ]
    )?]))
}

/// `routeExists()`.
fn route_exists(this: &Value, args: &[Value]) -> Outcome {
    let route_name = &args[0];
    match php::attempt(|| {
        this.get("router")?.call("generate", &[route_name])?;
        Ok(Value::from(true))
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Routing\Exception\RouteNotFoundException"],
            ) =>
        {
            return Ok(Value::from(false));
        }
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Routing\Exception\MissingMandatoryParametersException"],
            ) =>
        {
            return Ok(Value::from(true));
        }
        Err(thrown) => return Err(thrown),
    }
}
