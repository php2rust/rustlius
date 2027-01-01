//! `PagerfantaRuntime`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Twig/Extension/PagerfantaRuntime.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Twig\Extension\PagerfantaRuntime";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Twig\Extension\RuntimeExtensionInterface"])
.import(&[r"Pagerfanta\Cursor\Cursor", r"Pagerfanta\Cursor\CursorEncoderInterface", r"Pagerfanta\PagerInterface", r"Pagerfanta\PagerfantaInterface", r"Pagerfanta\Position\CursorPosition", r"Pagerfanta\Position\Position", r"Pagerfanta\RouteGenerator\PositionRouteGeneratorFactoryInterface", r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface", r"Pagerfanta\RouteGenerator\RouteGeneratorFactoryInterface", r"Pagerfanta\View\ViewFactoryInterface", r"Pagerfanta\View\ViewInterface"])
.property("private readonly string $defaultView")
.property("private readonly ViewFactoryInterface $viewFactory")
.property("private readonly RouteGeneratorFactoryInterface|PositionRouteGeneratorFactoryInterface $routeGeneratorFactory")
.property("private readonly ?string $defaultSequentialView")
.property("private readonly ?CursorEncoderInterface $cursorEncoder")
.method("__construct(\
                 string $defaultView, ViewFactoryInterface $viewFactory, \
                 RouteGeneratorFactoryInterface|PositionRouteGeneratorFactoryInterface \
                 $routeGeneratorFactory, ?string $defaultSequentialView = null, \
                 ?CursorEncoderInterface $cursorEncoder = null)", constructor)
.method("renderPagerfanta(\
                 PagerfantaInterface|PagerInterface $pagerfanta, string|array|null $viewName = \
                 null, array $options = []): string", render_pagerfanta)
.method("getPageUrl(PagerfantaInterface $pagerfanta, int $page, array $options = []): string", get_page_url)
.method("getPositionUrl(Position $position, array $options = []): string", get_position_url)
.method("encodeCursor(Cursor|CursorPosition $cursor): string", encode_cursor)
.method("private resolveView(\
                 PagerfantaInterface|PagerInterface $pagerfanta, ?string $viewName): \
                 ViewInterface", resolve_view)
.method("private viewSupports(\
                 ViewInterface $view, PagerfantaInterface|PagerInterface $pagerfanta): bool", view_supports)
.method("private createRouteGenerator(array $options = []): callable", create_route_generator)
.method("private createPositionRouteGenerator(\
                 array $options = []): PositionRouteGeneratorInterface", create_position_route_generator)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultView", args[0].clone())?;
    this.set("viewFactory", args[1].clone())?;
    this.set("routeGeneratorFactory", args[2].clone())?;
    this.set("defaultSequentialView", args[3].clone())?;
    this.set("cursorEncoder", args[4].clone())?;
    let route_generator_factory = &args[2];
    if !route_generator_factory
        .is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorFactoryInterface")
    {
        php::trigger_deprecation(&[
            &Value::from("pagerfanta/twig"),
            &Value::from("4.10"),
            &Value::from(
                "Using a route generator factory which does not implement \"%s\" with \"%s\" \
                 is deprecated.",
            ),
            &Value::from(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorFactoryInterface"),
            &Value::from(r"Pagerfanta\Twig\Extension\PagerfantaRuntime"),
        ])?;
    }
    Ok(Value::Null)
}

/// `renderPagerfanta()`.
fn render_pagerfanta(this: &Value, args: &[Value]) -> Outcome {
    let pagerfanta = &args[0];
    let mut view_name = args[1].clone();
    let mut options = args[2].clone();
    if php::is_array(&[&view_name])?.is_truthy() {
        options = view_name.clone();
        view_name = Value::Null;
    }
    let view = this.call(
        "resolveView",
        &[
            pagerfanta,
            &match view_name.clone() {
                value if value.is_truthy() => value,
                _ => Value::Null,
            },
        ],
    )?;
    if view.is_a(r"Pagerfanta\View\PagerViewInterface") {
        return view.call(
            "render",
            &[
                pagerfanta,
                &this.call("createPositionRouteGenerator", &[&options])?,
                &options,
            ],
        );
    }
    php::assert(&[&Value::from(
        pagerfanta.is_a(r"Pagerfanta\PagerfantaInterface"),
    )])?;
    let route_generator = if call_static(
        r"Pagerfanta\View\OptionableView",
        "acceptsPositionRouteGenerators",
        &[&view],
    )?
    .is_truthy()
    {
        this.call("createPositionRouteGenerator", &[&options])?
    } else {
        this.call("createRouteGenerator", &[&options])?
    };
    view.call("render", &[pagerfanta, &route_generator, &options])
}

/// `getPageUrl()`.
fn get_page_url(this: &Value, args: &[Value]) -> Outcome {
    let pagerfanta = &args[0];
    let page = &args[1];
    let options = &args[2];
    if ops::less(page, &Value::from(1)) || ops::less(&pagerfanta.call("getNbPages", &[])?, page) {
        return Err(php::exception(
            r"Pagerfanta\Exception\OutOfRangeCurrentPageException",
            &[&php::concat(&[
                &Value::from("Page '"),
                page,
                &Value::from("' is out of bounds"),
            ])?],
        )?);
    }
    if this
        .get("routeGeneratorFactory")?
        .is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorFactoryInterface")
    {
        return this
            .get("routeGeneratorFactory")?
            .call("createPositionRouteGenerator", &[options])?
            .run(&[&construct(r"Pagerfanta\Position\PagePosition", &[page])?]);
    }
    let route_generator = this.call("createRouteGenerator", &[options])?;
    route_generator.run(&[page])
}

/// `getPositionUrl()`.
fn get_position_url(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    let options = &args[1];
    let route_generator = this.call("createPositionRouteGenerator", &[options])?;
    route_generator.run(&[position])
}

/// `encodeCursor()`.
fn encode_cursor(this: &Value, args: &[Value]) -> Outcome {
    let cursor = &args[0];
    this.get("cursorEncoder")?.call(
        "encode",
        &[&if cursor.is_a(r"Pagerfanta\Position\CursorPosition") {
            cursor.get("cursor")?
        } else {
            cursor.clone()
        }],
    )
}

/// `resolveView()`.
fn resolve_view(this: &Value, args: &[Value]) -> Outcome {
    let pagerfanta = &args[0];
    let view_name = &args[1];
    let mut view = this.get("viewFactory")?.call(
        "get",
        &[&match view_name.clone() {
            Value::Null => this.get("defaultView")?,
            value => value,
        }],
    )?;
    if this.call("viewSupports", &[&view, pagerfanta])?.is_truthy() {
        return Ok(view);
    }
    if view_name.is_null() && !this.get("defaultSequentialView")?.is_null() {
        view = this
            .get("viewFactory")?
            .call("get", &[&this.get("defaultSequentialView")?])?;
        if this.call("viewSupports", &[&view, pagerfanta])?.is_truthy() {
            return Ok(view);
        }
    }
    Err(php::exception(
        r"Pagerfanta\Exception\InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("The \"%s\" view cannot render a pager of type \"%s\"%s."),
            &view.call("getName", &[])?,
            &php::get_debug_type(&[pagerfanta])?,
            &if view_name.is_null() && this.get("defaultSequentialView")?.is_null() {
                ", configure a default sequential view to render these pagers".into()
            } else {
                "".into()
            },
        ])?],
    )?)
}

/// `viewSupports()`.
fn view_supports(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let pagerfanta = &args[1];
    if view.is_a(r"Pagerfanta\View\PagerViewInterface") {
        return view.call("supports", &[pagerfanta]);
    }
    Ok(Value::from(
        pagerfanta.is_a(r"Pagerfanta\PagerfantaInterface"),
    ))
}

/// `createRouteGenerator()`.
fn create_route_generator(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    if this
        .get("routeGeneratorFactory")?
        .is_a(r"Pagerfanta\RouteGenerator\RouteGeneratorFactoryInterface")
    {
        return this
            .get("routeGeneratorFactory")?
            .call("create", &[options]);
    }
    construct(
        r"Pagerfanta\RouteGenerator\PageNumberRouteGenerator",
        &[&this
            .get("routeGeneratorFactory")?
            .call("createPositionRouteGenerator", &[options])?],
    )
}

/// `createPositionRouteGenerator()`.
fn create_position_route_generator(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    if this
        .get("routeGeneratorFactory")?
        .is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorFactoryInterface")
    {
        return this
            .get("routeGeneratorFactory")?
            .call("createPositionRouteGenerator", &[options]);
    }
    call_static(
        r"Pagerfanta\RouteGenerator\PageRouteGeneratorWrapper",
        "wrap",
        &[&this.call("createRouteGenerator", &[options])?],
    )
}
