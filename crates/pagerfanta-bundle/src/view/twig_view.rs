//! `TwigView`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Twig/View/TwigView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Twig\View\TwigView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\View")
        .implements(&[r"Pagerfanta\View\PagerViewInterface"])
        .import(&[
            r"Pagerfanta\PagerInterface",
            r"Pagerfanta\PagerfantaInterface",
            r"Twig\BlockChain",
            r"Twig\Environment",
            r"Twig\TemplateWrapper",
        ])
        .property("private string|array $template = '@Pagerfanta/default.html.twig'")
        .property("private readonly bool $useBlockChain")
        .property("private readonly Environment $twig")
        .property("private readonly string|array|null $defaultTemplate")
        .method(
            "__construct(Environment $twig, string|array|null $defaultTemplate = null)",
            constructor,
        )
        .method("getName(): string", get_name)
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
            "private renderSequential(\
                 PagerfantaInterface|PagerInterface $pager, callable $routeGenerator, array \
                 $options): string",
            render_sequential,
        )
        .method(
            "private loadTemplate(string|array $template): TemplateWrapper|BlockChain",
            load_template,
        )
        .method(
            "protected initializeOptions(array $options): void",
            initialize_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("twig", args[0].clone())?;
    this.set("defaultTemplate", args[1].clone())?;
    this.set(
        "useBlockChain",
        php::class_exists(&[&Value::from(r"Twig\BlockChain")])?,
    )?;
    Ok(Value::Null)
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("twig".into())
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
            &Value::from("pagerfanta/twig"),
            &Value::from("4.10"),
            &Value::from(
                "Passing a page number based route generator to \"%s::render()\" is \
                 deprecated, pass an instance of \"%s\" instead.",
            ),
            &Value::from(r"Pagerfanta\Twig\View\TwigView"),
            &Value::from(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface"),
        ])?;
    }
    if !pager.is_a(r"Pagerfanta\PagerfantaInterface")
        || same(
            &Value::from(true),
            &match options.item(&Value::from("sequential"))? {
                Value::Null => Value::from(false),
                value => value,
            },
        )
    {
        return this.call("renderSequential", &[pager, route_generator, options]);
    }
    this.call("initializePagerfanta", &[pager])?;
    this.call("initializeOptions", &[options])?;
    this.call("calculateStartAndEndPage", &[])?;
    this.call("loadTemplate", &[&this.get("template")?])?.call("renderBlock", &[&Value::from("pager_widget"), &Value::from(php_array!["pagerfanta" => pager.clone(), "route_generator" => construct(r"Pagerfanta\RouteGenerator\PageNumberRouteGenerator", &[route_generator])?, "options" => options.clone(), "sequential" => false, "start_page" => this.get("startPage")?, "end_page" => this.get("endPage")?, "current_page" => this.get("currentPage")?, "nb_pages" => this.get("nbPages")?, "position" => Value::Null])])
}

/// `renderSequential()`.
fn render_sequential(this: &Value, args: &[Value]) -> Outcome {
    let pager = &args[0];
    let route_generator = &args[1];
    let options = &args[2];
    this.call("initializeOptions", &[options])?;
    let previous_position = if !pager.call("hasPreviousPage", &[])?.is_truthy() {
        Value::Null
    } else if pager.is_a(r"Pagerfanta\PagerInterface") {
        pager.call("getPreviousPosition", &[])?
    } else {
        construct(
            r"Pagerfanta\Position\PagePosition",
            &[&pager.call("getPreviousPage", &[])?],
        )?
    };
    let next_position = if !pager.call("hasNextPage", &[])?.is_truthy() {
        Value::Null
    } else if pager.is_a(r"Pagerfanta\PagerInterface") {
        pager.call("getNextPosition", &[])?
    } else {
        construct(
            r"Pagerfanta\Position\PagePosition",
            &[&pager.call("getNextPage", &[])?],
        )?
    };
    this.call("loadTemplate", &[&this.get("template")?])?.call("renderBlock", &[&Value::from("pager_widget"), &Value::from(php_array!["pagerfanta" => pager.clone(), "route_generator" => construct(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorDecorator", &[&call_static(r"Pagerfanta\RouteGenerator\PageRouteGeneratorWrapper", "wrap", &[route_generator])?])?, "options" => options.clone(), "sequential" => true, "supports_backward_navigation" => !pager.is_a(r"Pagerfanta\CursorPagerInterface") || pager.call("supportsBackwardNavigation", &[])?.is_truthy(), "previous_position" => previous_position.clone(), "next_position" => next_position.clone(), "previous_page" => if previous_position.is_a(r"Pagerfanta\Position\PagePosition") { previous_position.get("page")? } else { Value::Null }, "next_page" => if next_position.is_a(r"Pagerfanta\Position\PagePosition") { next_position.get("page")? } else { Value::Null }])])
}

/// `loadTemplate()`.
fn load_template(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    if php::is_string(&[template])?.is_truthy() {
        return this.get("twig")?.call("load", &[template]);
    }
    if !this.get("useBlockChain")?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Rendering a pager with a list of templates requires twig/twig 3.29 or later, \
                 try running \"composer require twig/twig:^3.29\".",
            )],
        )?);
    }
    construct(
        r"Twig\BlockChain",
        &[
            &this.get("twig")?,
            &php::array_values(&[&php::array_unique(&[&php::array_merge(&[
                &php::to_array(template)?,
                &php::to_array(&php::to_array(&this.get("defaultTemplate")?)?)?,
                &Value::from(php_array!["@Pagerfanta/default.html.twig"]),
            ])?])?])?,
        ],
    )
}

/// `initializeOptions()`.
fn initialize_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set(
        "template",
        match options.item(&Value::from("template"))? {
            Value::Null => match this.get("defaultTemplate")? {
                Value::Null => "@Pagerfanta/default.html.twig".into(),
                value => value,
            },
            value => value,
        },
    )?;
    this.call_of(r"Pagerfanta\View\View", "initializeOptions", &[options])?;
    Ok(Value::Null)
}
