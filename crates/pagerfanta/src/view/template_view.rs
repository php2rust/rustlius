//! `TemplateView`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/TemplateView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\TemplateView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Pagerfanta\View\View")
        .import(&[
            r"Pagerfanta\PagerfantaInterface",
            r"Pagerfanta\View\Template\TemplateInterface",
        ])
        .property("private readonly TemplateInterface $baseTemplate")
        .property("private TemplateInterface $template")
        .method(
            "__construct(?TemplateInterface $template = null)",
            constructor,
        )
        .method(
            "protected createDefaultTemplate(): TemplateInterface",
            |_, _| {
                Err(php::abstract_method(
                    r"Pagerfanta\View\TemplateView",
                    "createDefaultTemplate",
                ))
            },
        )
        .method(
            "render(\
                 PagerfantaInterface $pagerfanta, callable $routeGenerator, array $options = \
                 []): string",
            render,
        )
        .method(
            "private configureTemplate(callable $routeGenerator, array $options): void",
            configure_template,
        )
        .method("private generate(): string", generate)
        .method(
            "private generateContainer(string $pages): string",
            generate_container,
        )
        .method("private generatePages(): string", generate_pages)
        .method("private previous(): string", previous)
        .method("private first(): string", first)
        .method("private secondIfStartIs3(): string", second_if_start_is3)
        .method(
            "private dotsIfStartIsOver3(): string",
            dots_if_start_is_over3,
        )
        .method("private pages(): string", pages)
        .method("private page(int $page): string", page)
        .method(
            "private dotsIfEndIsUnder3ToLast(): string",
            dots_if_end_is_under3_to_last,
        )
        .method(
            "private secondToLastIfEndIs3ToLast(): string",
            second_to_last_if_end_is3_to_last,
        )
        .method("private last(): string", last)
        .method("private next(): string", next)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    this.set(
        "baseTemplate",
        match template.clone() {
            Value::Null => this.call("createDefaultTemplate", &[])?,
            value => value,
        },
    )?;
    this.set("template", this.get("baseTemplate")?)?;
    if !this
        .get("baseTemplate")?
        .is_a(r"Pagerfanta\View\Template\SequentialTemplateInterface")
    {
        php::trigger_deprecation(&[
            &Value::from("pagerfanta/core"),
            &Value::from("4.10"),
            &Value::from(
                "Using a template which does not implement \"%s\" with \"%s\" is deprecated, \
                 the \"%s\" template will be required to implement it in 5.0.",
            ),
            &Value::from(r"Pagerfanta\View\Template\SequentialTemplateInterface"),
            &php::class_of(this),
            &php::get_debug_type(&[&this.get("baseTemplate")?])?,
        ])?;
    }
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let pagerfanta = &args[0];
    let mut route_generator = args[1].clone();
    let options = &args[2];
    if route_generator.is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface") {
        route_generator = construct(
            r"Pagerfanta\RouteGenerator\PageNumberRouteGenerator",
            &[&route_generator],
        )?;
    } else {
        php::trigger_deprecation(&[
            &Value::from("pagerfanta/core"),
            &Value::from("4.10"),
            &Value::from(
                "Passing a page number based route generator to \"%s::render()\" is \
                 deprecated, pass an instance of \"%s\" instead.",
            ),
            &php::class_of(this),
            &Value::from(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface"),
        ])?;
    }
    this.set("template", php::clone(&this.get("baseTemplate")?)?)?;
    this.call("initializePagerfanta", &[pagerfanta])?;
    this.call("initializeOptions", &[options])?;
    this.call("configureTemplate", &[&route_generator, options])?;
    this.call("generate", &[])
}

/// `configureTemplate()`.
fn configure_template(this: &Value, args: &[Value]) -> Outcome {
    let route_generator = &args[0];
    let options = &args[1];
    this.get("template")?
        .call("setRouteGenerator", &[route_generator])?;
    this.get("template")?.call("setOptions", &[options])?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, _: &[Value]) -> Outcome {
    this.call("generateContainer", &[&this.call("generatePages", &[])?])
}

/// `generateContainer()`.
fn generate_container(this: &Value, args: &[Value]) -> Outcome {
    let pages = &args[0];
    php::str_replace(&[
        &Value::from("%pages%"),
        pages,
        &this.get("template")?.call("container", &[])?,
    ])
}

/// `generatePages()`.
fn generate_pages(this: &Value, _: &[Value]) -> Outcome {
    this.call("calculateStartAndEndPage", &[])?;
    php::concat(&[
        &this.call("previous", &[])?,
        &this.call("first", &[])?,
        &this.call("secondIfStartIs3", &[])?,
        &this.call("dotsIfStartIsOver3", &[])?,
        &this.call("pages", &[])?,
        &this.call("dotsIfEndIsUnder3ToLast", &[])?,
        &this.call("secondToLastIfEndIs3ToLast", &[])?,
        &this.call("last", &[])?,
        &this.call("next", &[])?,
    ])
}

/// `previous()`.
fn previous(this: &Value, _: &[Value]) -> Outcome {
    if this
        .get("pagerfanta")?
        .call("hasPreviousPage", &[])?
        .is_truthy()
    {
        return this.get("template")?.call(
            "previousEnabled",
            &[&this.get("pagerfanta")?.call("getPreviousPage", &[])?],
        );
    }
    this.get("template")?.call("previousDisabled", &[])
}

/// `first()`.
fn first(this: &Value, _: &[Value]) -> Outcome {
    if ops::less(&Value::from(1), &this.get("startPage")?) {
        return this.get("template")?.call("first", &[]);
    }
    Ok("".into())
}

/// `secondIfStartIs3()`.
fn second_if_start_is3(this: &Value, _: &[Value]) -> Outcome {
    if same(&Value::from(3), &this.get("startPage")?) {
        return this.get("template")?.call("page", &[&Value::from(2)]);
    }
    Ok("".into())
}

/// `dotsIfStartIsOver3()`.
fn dots_if_start_is_over3(this: &Value, _: &[Value]) -> Outcome {
    if ops::less(&Value::from(3), &this.get("startPage")?) {
        return this.get("template")?.call("separator", &[]);
    }
    Ok("".into())
}

/// `pages()`.
fn pages(this: &Value, _: &[Value]) -> Outcome {
    let mut pages = "".into();
    for (_, page) in php::range(&[&this.get("startPage")?, &this.get("endPage")?])?.pairs()? {
        pages = php::concat(&[&pages, &this.call("page", &[&page])?])?;
    }
    Ok(pages)
}

/// `page()`.
fn page(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    if same(page, &this.get("currentPage")?) {
        return this.get("template")?.call("current", &[page]);
    }
    this.get("template")?.call("page", &[page])
}

/// `dotsIfEndIsUnder3ToLast()`.
fn dots_if_end_is_under3_to_last(this: &Value, _: &[Value]) -> Outcome {
    if ops::less(
        &this.get("endPage")?,
        &this.call("toLast", &[&Value::from(3)])?,
    ) {
        return this.get("template")?.call("separator", &[]);
    }
    Ok("".into())
}

/// `secondToLastIfEndIs3ToLast()`.
fn second_to_last_if_end_is3_to_last(this: &Value, _: &[Value]) -> Outcome {
    if loose(
        &this.get("endPage")?,
        &this.call("toLast", &[&Value::from(3)])?,
    ) {
        return this
            .get("template")?
            .call("page", &[&this.call("toLast", &[&Value::from(2)])?]);
    }
    Ok("".into())
}

/// `last()`.
fn last(this: &Value, _: &[Value]) -> Outcome {
    if ops::less(
        &this.get("endPage")?,
        &this.get("pagerfanta")?.call("getNbPages", &[])?,
    ) {
        return this
            .get("template")?
            .call("last", &[&this.get("pagerfanta")?.call("getNbPages", &[])?]);
    }
    Ok("".into())
}

/// `next()`.
fn next(this: &Value, _: &[Value]) -> Outcome {
    if this
        .get("pagerfanta")?
        .call("hasNextPage", &[])?
        .is_truthy()
    {
        return this.get("template")?.call(
            "nextEnabled",
            &[&this.get("pagerfanta")?.call("getNextPage", &[])?],
        );
    }
    this.get("template")?.call("nextDisabled", &[])
}
