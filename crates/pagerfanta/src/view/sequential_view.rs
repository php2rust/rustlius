//! `SequentialView`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/SequentialView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\SequentialView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\View\PagerViewInterface",
            r"Pagerfanta\View\ViewInterface",
        ])
        .import(&[
            r"Pagerfanta\PagerInterface",
            r"Pagerfanta\PagerfantaInterface",
            r"Pagerfanta\View\Template\SequentialTemplateInterface",
        ])
        .property("private readonly SequentialTemplateInterface $template")
        .property("private readonly string $name")
        .method(
            "__construct(SequentialTemplateInterface $template, string $name = 'sequential')",
            constructor,
        )
        .getter("getName(): string", "name")
        .method(
            "supports(PagerfantaInterface|PagerInterface $pager): bool",
            supports,
        )
        .method(
            "render(\
                 PagerfantaInterface|PagerInterface $pager, callable $routeGenerator, array \
                 $options = []): string",
            render,
        )
        .method(
            "private previous(\
                 SequentialTemplateInterface $template, PagerfantaInterface|PagerInterface \
                 $pager): string",
            previous,
        )
        .method(
            "private next(\
                 SequentialTemplateInterface $template, PagerfantaInterface|PagerInterface \
                 $pager): string",
            next,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("template", args[0].clone())?;
    this.set("name", args[1].clone())?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let pager = &args[0];
    let route_generator = &args[1];
    let options = &args[2];
    if !route_generator.is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface") {
        php::trigger_deprecation(&[
            &Value::from("pagerfanta/core"),
            &Value::from("4.10"),
            &Value::from(
                "Passing a page number based route generator to \"%s::render()\" is \
                 deprecated, pass an instance of \"%s\" instead.",
            ),
            &Value::from(r"Pagerfanta\View\SequentialView"),
            &Value::from(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface"),
        ])?;
    }
    let template = php::clone(&this.get("template")?)?;
    template.call(
        "setPositionRouteGenerator",
        &[&call_static(
            r"Pagerfanta\RouteGenerator\PageRouteGeneratorWrapper",
            "wrap",
            &[route_generator],
        )?],
    )?;
    template.call("setOptions", &[options])?;
    php::str_replace(&[
        &Value::from("%pages%"),
        &php::concat(&[
            &this.call("previous", &[&template, pager])?,
            &this.call("next", &[&template, pager])?,
        ])?,
        &template.call("container", &[])?,
    ])
}

/// `previous()`.
fn previous(_: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let pager = &args[1];
    if pager.is_a(r"Pagerfanta\CursorPagerInterface")
        && !pager.call("supportsBackwardNavigation", &[])?.is_truthy()
    {
        return Ok("".into());
    }
    if !pager.call("hasPreviousPage", &[])?.is_truthy() {
        return template.call("previousDisabled", &[]);
    }
    let position = if pager.is_a(r"Pagerfanta\PagerInterface") {
        pager.call("getPreviousPosition", &[])?
    } else {
        construct(
            r"Pagerfanta\Position\PagePosition",
            &[&pager.call("getPreviousPage", &[])?],
        )?
    };
    template.call("previousEnabledForPosition", &[&position])
}

/// `next()`.
fn next(_: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let pager = &args[1];
    if !pager.call("hasNextPage", &[])?.is_truthy() {
        return template.call("nextDisabled", &[]);
    }
    let position = if pager.is_a(r"Pagerfanta\PagerInterface") {
        pager.call("getNextPosition", &[])?
    } else {
        construct(
            r"Pagerfanta\Position\PagePosition",
            &[&pager.call("getNextPage", &[])?],
        )?
    };
    template.call("nextEnabledForPosition", &[&position])
}
