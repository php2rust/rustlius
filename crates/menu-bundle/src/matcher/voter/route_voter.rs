//! `RouteVoter`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Matcher/Voter/RouteVoter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Matcher\Voter\RouteVoter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Matcher\Voter\VoterInterface"])
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private RequestStack $requestStack")
        .method("__construct(RequestStack $requestStack)", constructor)
        .method("matchItem(ItemInterface $item): ?bool", match_item)
        .method(
            "private isMatchingRoute(Request $request, array $testedRoute): bool",
            is_matching_route,
        )
        .method(
            "private isMatchingParameters(Request $request, array $testedRoute): bool",
            is_matching_parameters,
        )
        .method(
            "private isMatchingQueryParameters(Request $request, array $testedRoute): bool",
            is_matching_query_parameters,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    Ok(Value::Null)
}

/// `matchItem()`.
fn match_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if request.is_null() {
        return Ok(Value::Null);
    }
    let route = request
        .get("attributes")?
        .call("get", &[&Value::from("_route")])?;
    if route.is_null() {
        return Ok(Value::Null);
    }
    let routes = php::to_array(&item.call(
        "getExtra",
        &[&Value::from("routes"), &Value::from(PhpArray::new())],
    )?)?;
    for (_, mut tested_route) in routes.pairs()? {
        if php::is_string(&[&tested_route])?.is_truthy() {
            tested_route = Value::from(php_array!["route" => tested_route.clone()]);
        }
        if !php::is_array(&[&tested_route])?.is_truthy() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&Value::from(
                    "Routes extra items must be strings or arrays.",
                )],
            )?);
        }
        if this
            .call("isMatchingRoute", &[&request, &tested_route])?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::Null)
}

/// `isMatchingRoute()`.
fn is_matching_route(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let tested_route = &args[1];
    let route = request
        .get("attributes")?
        .call("get", &[&Value::from("_route")])?;
    if tested_route.has_item(&Value::from("route"))? {
        if !same(&route, &tested_route.item(&Value::from("route"))?) {
            return Ok(Value::from(false));
        }
    } else if tested_route.item(&Value::from("pattern"))?.is_truthy() {
        if !php::preg_match(&[&tested_route.item(&Value::from("pattern"))?, &route])?.is_truthy() {
            return Ok(Value::from(false));
        }
    } else {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "Routes extra items must have a \"route\" or \"pattern\" key.",
            )],
        )?);
    }
    Ok(Value::from(
        this.call("isMatchingParameters", &[request, tested_route])?
            .is_truthy()
            && this
                .call("isMatchingQueryParameters", &[request, tested_route])?
                .is_truthy(),
    ))
}

/// `isMatchingParameters()`.
fn is_matching_parameters(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let tested_route = &args[1];
    if !tested_route.has_item(&Value::from("parameters"))? {
        return Ok(Value::from(true));
    }
    let route_parameters = request.get("attributes")?.call(
        "get",
        &[&Value::from("_route_params"), &Value::from(PhpArray::new())],
    )?;
    for (name, value) in tested_route.item(&Value::from("parameters"))?.pairs()? {
        if !route_parameters.has_item(&name)?
            || !same(
                &php::strval(&route_parameters.item(&name)?)?,
                &php::strval(&value)?,
            )
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}

/// `isMatchingQueryParameters()`.
fn is_matching_query_parameters(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let tested_route = &args[1];
    if !tested_route.has_item(&Value::from("query_parameters"))? {
        return Ok(Value::from(true));
    }
    let route_query_parameters = request.get("query")?.call("all", &[])?;
    for (name, value) in tested_route
        .item(&Value::from("query_parameters"))?
        .pairs()?
    {
        if !route_query_parameters.has_item(&name)?
            || php::is_array(&[&route_query_parameters.item(&name)?])?.is_truthy()
            || !same(
                &php::strval(&route_query_parameters.item(&name)?)?,
                &php::strval(&value)?,
            )
        {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
