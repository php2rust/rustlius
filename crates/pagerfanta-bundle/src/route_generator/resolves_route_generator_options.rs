//! `ResolvesRouteGeneratorOptions`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/RouteGenerator/ResolvesRouteGeneratorOptions.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn resolves_route_generator_options(class: Class) -> Class {
    class.method(
        "private resolveOptions(array $options): array",
        resolve_options,
    )
}

/// `resolveOptions()`.
fn resolve_options(this: &Value, args: &[Value]) -> Outcome {
    let mut options = args[0].clone();
    options = php::array_replace(&[
        &Value::from(
            php_array!["routeName" => Value::Null, "routeParams" => Value::from(PhpArray::new()), "pageParameter" => "[page]", "cursorParameter" => "[cursor]", "omitFirstPage" => false],
        ),
        &options,
    ])?;
    if options.item(&Value::from("routeName"))?.is_null() {
        let request = this.get("requestStack")?.call("getCurrentRequest", &[])?;
        if request.is_null() {
            return Err(php::exception(
                r"Pagerfanta\Exception\RuntimeException",
                &[&Value::from(
                    "The request aware route generator can not be used when there is not an active \
                 request.",
                )],
            )?);
        }
        if !this
            .get("requestStack")?
            .call("getParentRequest", &[])?
            .is_null()
        {
            return Err(php::exception(
                r"Pagerfanta\Exception\RuntimeException",
                &[&Value::from(
                    "The request aware route generator can not guess the route when used in a \
                 sub-request, pass the \"routeName\" option to use this generator.",
                )],
            )?);
        }
        php::assign(
            &mut options,
            &[Some("routeName".into())],
            request
                .get("attributes")?
                .call("get", &[&Value::from("_route")])?,
        )?;
        if !php::is_array(&[&options.item(&Value::from("routeParams"))?])?.is_truthy() {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("The \"routeParams\" option must be an array, \"%s\" given."),
                    &php::get_debug_type(&[&options.item(&Value::from("routeParams"))?])?,
                ])?],
            )?);
        }
        let request_route_params = request.get("attributes")?.call(
            "get",
            &[&Value::from("_route_params"), &Value::from(PhpArray::new())],
        )?;
        let default_route_params = php::array_merge(&[
            &request.get("query")?.call("all", &[])?,
            &if php::is_array(&[&request_route_params])?.is_truthy() {
                request_route_params.clone()
            } else {
                Value::from(PhpArray::new())
            },
        ])?;
        {
            let value = php::array_merge(&[
                &default_route_params,
                &options.item(&Value::from("routeParams"))?,
            ])?;
            php::assign(&mut options, &[Some("routeParams".into())], value)?;
        }
    }
    Ok(options)
}
