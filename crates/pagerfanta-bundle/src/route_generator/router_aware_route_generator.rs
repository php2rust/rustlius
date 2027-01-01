//! `RouterAwareRouteGenerator`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/RouteGenerator/RouterAwareRouteGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwareRouteGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\RouteGenerator\RouteGeneratorInterface"])
        .import(&[
            r"Symfony\Component\PropertyAccess\PropertyAccessorInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("private readonly UrlGeneratorInterface $router")
        .property("private readonly PropertyAccessorInterface $propertyAccessor")
        .property("private readonly array $options")
        .method(
            "__construct(\
                 UrlGeneratorInterface $router, PropertyAccessorInterface $propertyAccessor, \
                 array $options = [])",
            constructor,
        )
        .method("__invoke(int $page): string", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("propertyAccessor", args[1].clone())?;
    this.set("options", args[2].clone())?;
    let options = &args[2];
    php::trigger_deprecation(&[
        &Value::from("babdev/pagerfanta-bundle"),
        &Value::from("4.7"),
        &Value::from("The \"%s\" class is deprecated, use the \"%s\" class instead."),
        &Value::from(r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwareRouteGenerator"),
        &Value::from(r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwarePositionRouteGenerator"),
    ])?;
    if !options.has_item(&Value::from("routeName"))? {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The \"%s\" class options requires a \"routeName\" parameter to be set.",
                ),
                &Value::from(r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwareRouteGenerator"),
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let page_parameter = match this.get("options")?.item(&Value::from("pageParameter"))? {
        Value::Null => "[page]".into(),
        value => value,
    };
    let omit_first_page = match this.get("options")?.item(&Value::from("omitFirstPage"))? {
        Value::Null => Value::from(false),
        value => value,
    };
    let mut route_params = match this.get("options")?.item(&Value::from("routeParams"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let reference_type = match this.get("options")?.item(&Value::from("referenceType"))? {
        Value::Null => Value::from(1),
        value => value,
    };
    let page_property_path = construct(
        r"Symfony\Component\PropertyAccess\PropertyPath",
        &[&page_parameter],
    )?;
    if omit_first_page.is_truthy() {
        route_params = php::set_at_path(
            &this.get("propertyAccessor")?,
            &[
                &route_params,
                &page_property_path,
                &if ops::less(&Value::from(1), page) {
                    page.clone()
                } else {
                    Value::Null
                },
            ],
        )?;
    } else {
        route_params = php::set_at_path(
            &this.get("propertyAccessor")?,
            &[&route_params, &page_property_path, page],
        )?;
    }
    this.get("router")?.call(
        "generate",
        &[
            &this.get("options")?.item(&Value::from("routeName"))?,
            &route_params,
            &reference_type,
        ],
    )
}
