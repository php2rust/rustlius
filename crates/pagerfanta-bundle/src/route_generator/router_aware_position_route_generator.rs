//! `RouterAwarePositionRouteGenerator`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/RouteGenerator/RouterAwarePositionRouteGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwarePositionRouteGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface"])
        .import(&[
            r"Pagerfanta\Cursor\CursorEncoderInterface",
            r"Pagerfanta\Position\Position",
            r"Symfony\Component\PropertyAccess\PropertyAccessorInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("private readonly UrlGeneratorInterface $router")
        .property("private readonly PropertyAccessorInterface $propertyAccessor")
        .property("private readonly CursorEncoderInterface $cursorEncoder")
        .property("private readonly array $options")
        .method(
            "__construct(\
                 UrlGeneratorInterface $router, PropertyAccessorInterface $propertyAccessor, \
                 CursorEncoderInterface $cursorEncoder, array $options)",
            constructor,
        )
        .method("__invoke(Position $position): string", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("propertyAccessor", args[1].clone())?;
    this.set("cursorEncoder", args[2].clone())?;
    this.set("options", args[3].clone())?;
    let options = &args[3];
    if !options.has_item(&Value::from("routeName"))? {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The \"%s\" class options requires a \"routeName\" parameter to be set.",
                ),
                &Value::from(
                    r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwarePositionRouteGenerator",
                ),
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    let page_property_path = construct(
        r"Symfony\Component\PropertyAccess\PropertyPath",
        &[
            &match this.get("options")?.item(&Value::from("pageParameter"))? {
                Value::Null => "[page]".into(),
                value => value,
            },
        ],
    )?;
    let cursor_property_path = construct(
        r"Symfony\Component\PropertyAccess\PropertyPath",
        &[
            &match this.get("options")?.item(&Value::from("cursorParameter"))? {
                Value::Null => "[cursor]".into(),
                value => value,
            },
        ],
    )?;
    let mut route_params = match this.get("options")?.item(&Value::from("routeParams"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if position.is_a(r"Pagerfanta\Position\PagePosition") {
        let omit_first_page = match this.get("options")?.item(&Value::from("omitFirstPage"))? {
            Value::Null => Value::from(false),
            value => value,
        };
        route_params = php::set_at_path(
            &this.get("propertyAccessor")?,
            &[
                &route_params,
                &page_property_path,
                &if omit_first_page.is_truthy() && same(&Value::from(1), &position.get("page")?) {
                    Value::Null
                } else {
                    position.get("page")?
                },
            ],
        )?;
        route_params = php::set_at_path(
            &this.get("propertyAccessor")?,
            &[&route_params, &cursor_property_path, &Value::Null],
        )?;
    } else if position.is_a(r"Pagerfanta\Position\CursorPosition") {
        route_params = php::set_at_path(
            &this.get("propertyAccessor")?,
            &[
                &route_params,
                &cursor_property_path,
                &this
                    .get("cursorEncoder")?
                    .call("encode", &[&position.get("cursor")?])?,
            ],
        )?;
        route_params = php::set_at_path(
            &this.get("propertyAccessor")?,
            &[&route_params, &page_property_path, &Value::Null],
        )?;
    } else {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The \"%s\" route generator does not support \"%s\" positions."),
                &Value::from(
                    r"BabDev\PagerfantaBundle\RouteGenerator\RouterAwarePositionRouteGenerator",
                ),
                &php::get_debug_type(&[position])?,
            ])?],
        )?);
    }
    this.get("router")?.call(
        "generate",
        &[
            &this.get("options")?.item(&Value::from("routeName"))?,
            &route_params,
            &match this.get("options")?.item(&Value::from("referenceType"))? {
                Value::Null => Value::from(1),
                value => value,
            },
        ],
    )
}
