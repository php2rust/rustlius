//! `OptionableView`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/OptionableView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\OptionableView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\View\ViewInterface"])
        .import(&[
            r"Pagerfanta\PagerInterface",
            r"Pagerfanta\PagerfantaInterface",
        ])
        .property("private readonly ViewInterface $view")
        .property("private readonly array $defaultOptions")
        .method(
            "__construct(ViewInterface $view, array $defaultOptions)",
            constructor,
        )
        .method(
            "render(\
                 PagerfantaInterface $pagerfanta, callable $routeGenerator, array $options = \
                 []): string",
            render,
        )
        .method(
            "supports(PagerfantaInterface|PagerInterface $pager): bool",
            supports,
        )
        .method("getName(): string", get_name)
        .method(
            "static acceptsPositionRouteGenerators(ViewInterface $view): bool",
            accepts_position_route_generators,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("view", args[0].clone())?;
    this.set("defaultOptions", args[1].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let pagerfanta = &args[0];
    let mut route_generator = args[1].clone();
    let options = &args[2];
    if route_generator.is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface")
        && !this
            .call("acceptsPositionRouteGenerators", &[&this.get("view")?])?
            .is_truthy()
    {
        route_generator = construct(
            r"Pagerfanta\RouteGenerator\PageNumberRouteGenerator",
            &[&route_generator],
        )?;
    }
    this.get("view")?.call(
        "render",
        &[
            pagerfanta,
            &route_generator,
            &php::array_merge(&[
                &php::to_array(&this.get("defaultOptions")?)?,
                &php::to_array(options)?,
            ])?,
        ],
    )
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let pager = &args[0];
    if this
        .get("view")?
        .is_a(r"Pagerfanta\View\PagerViewInterface")
        || this.get("view")?.is_a(r"Pagerfanta\View\View")
        || this.get("view")?.is_a(r"Pagerfanta\View\OptionableView")
    {
        return this.get("view")?.call("supports", &[pager]);
    }
    Ok(Value::from(pager.is_a(r"Pagerfanta\PagerfantaInterface")))
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("optionable".into())
}

/// `acceptsPositionRouteGenerators()`.
fn accepts_position_route_generators(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    Ok(Value::from(
        view.is_a(r"Pagerfanta\View\PagerViewInterface")
            || view.is_a(r"Pagerfanta\View\TemplateView")
            || view.is_a(r"Pagerfanta\View\OptionableView"),
    ))
}
