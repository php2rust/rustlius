//! `Template`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Template/Template.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Template\Template";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Pagerfanta\View\Template\TemplateInterface"])
        .import(&[
            "Closure",
            r"Pagerfanta\Position\Position",
            r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface",
        ])
        .property("private array $options")
        .property("private $routeGenerator")
        .property("private ?PositionRouteGeneratorInterface $positionRouteGenerator = null")
        .property("private ?array $link = null")
        .method("__construct()", constructor)
        .setter(
            "setRouteGenerator(callable $routeGenerator): void",
            "routeGenerator",
        )
        .setter(
            "setPositionRouteGenerator(PositionRouteGeneratorInterface $routeGenerator): void",
            "positionRouteGenerator",
        )
        .method("setOptions(array $options): void", set_options)
        .method("protected generateRoute(int $page): string", generate_route)
        .method(
            "protected generateRouteForPosition(Position $position): string",
            generate_route_for_position,
        )
        .method(
            "protected linkAttributes(string $relation, Position $position): array",
            link_attributes,
        )
        .method(
            "protected renderLinkAttributes(): string",
            render_link_attributes,
        )
        .method(
            "protected renderLink(string $relation, Position $position, Closure $render): string",
            render_link,
        )
        .method(
            "protected renderPageLink(string $relation, int $page, Closure $render): string",
            render_page_link,
        )
        .method("protected getDefaultOptions(): array", get_default_options)
        .method("private getRouteGenerator(): callable", get_route_generator)
        .method("protected option(string $name)", option)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("options", this.call("getDefaultOptions", &[])?)?;
    Ok(Value::Null)
}

/// `setOptions()`.
fn set_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set(
        "options",
        php::array_merge(&[&this.get("options")?, options])?,
    )?;
    Ok(Value::Null)
}

/// `generateRoute()`.
fn generate_route(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let generator = this.call("getRouteGenerator", &[])?;
    generator.run(&[page])
}

/// `generateRouteForPosition()`.
fn generate_route_for_position(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    if !this
        .get("positionRouteGenerator")?
        .is_a(r"Pagerfanta\RouteGenerator\PositionRouteGeneratorInterface")
    {
        return Err(php::exception(
            r"Pagerfanta\Exception\RuntimeException",
            &[&php::sprintf(&[
                &Value::from(
                    "The position route generator was not set to the template, ensure you call \
                 %s::setPositionRouteGenerator().",
                ),
                &php::class_of(this),
            ])?],
        )?);
    }
    this.get("positionRouteGenerator")?.run(&[position])
}

/// `linkAttributes()`.
fn link_attributes(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(PhpArray::new()))
}

/// `renderLinkAttributes()`.
fn render_link_attributes(this: &Value, _: &[Value]) -> Outcome {
    if this.get("link")?.is_null() {
        return Ok("".into());
    }
    let mut html = "".into();
    for (mut name, value) in this
        .call(
            "linkAttributes",
            &php::values(&this.get("link")?)?.iter().collect::<Vec<_>>(),
        )?
        .pairs()?
    {
        name = php::strval(&name)?;
        if !same(
            &Value::from(1),
            &php::preg_match(&[&Value::from("/^[a-zA-Z_:][a-zA-Z0-9_:.-]*$/"), &name])?,
        ) {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("The link attribute name \"%s\" is not valid."),
                    &name,
                ])?],
            )?);
        }
        if php::in_array(&[
            &php::strtolower(&[&name])?,
            &Value::from(php_array!["href", "rel", "class"]),
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from(
                        "The \"%s\" link attribute is controlled by the template and cannot be set.",
                    ),
                    &name,
                ])?],
            )?);
        }
        if value.is_null() || same(&Value::from(false), &value) {
            continue;
        }
        html = if same(&Value::from(true), &value) {
            php::concat(&[&html, &Value::from(" "), &name])?
        } else {
            php::concat(&[
                &html,
                &php::sprintf(&[
                    &Value::from(" %s=\"%s\""),
                    &name,
                    &php::htmlspecialchars(&[&php::strval(&value)?])?,
                ])?,
            ])?
        };
    }
    Ok(html)
}

/// `renderLink()`.
fn render_link(this: &Value, args: &[Value]) -> Outcome {
    let relation = &args[0];
    let position = &args[1];
    let render = &args[2];
    if !this.get("link")?.is_null() {
        return render.run(&[]);
    }
    this.set(
        "link",
        Value::from(php_array![relation.clone(), position.clone()]),
    )?;
    let outcome = php::attempt(|| render.run(&[]));
    this.set("link", Value::Null)?;
    match outcome {
        Ok(value) => return Ok(value),
        Err(thrown) => return Err(thrown),
    }
}

/// `renderPageLink()`.
fn render_page_link(this: &Value, args: &[Value]) -> Outcome {
    let relation = &args[0];
    let page = &args[1];
    let render = &args[2];
    if ops::less(page, &Value::from(1)) {
        return render.run(&[]);
    }
    this.call(
        "renderLink",
        &[
            relation,
            &construct(r"Pagerfanta\Position\PagePosition", &[page])?,
            render,
        ],
    )
}

/// `getDefaultOptions()`.
fn get_default_options(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(PhpArray::new()))
}

/// `getRouteGenerator()`.
fn get_route_generator(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("routeGenerator")?.is_truthy() {
        return Err(php::exception(
            r"Pagerfanta\Exception\RuntimeException",
            &[&php::sprintf(&[
                &Value::from(
                    "The route generator was not set to the template, ensure you call \
                 %s::setRouteGenerator().",
                ),
                &php::class_of(this),
            ])?],
        )?);
    }
    this.get("routeGenerator")
}

/// `option()`.
fn option(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.get("options")?.has_item(name)? {
        return Err(php::exception(
            r"Pagerfanta\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The option \"%s\" does not exist."),
                name,
            ])?],
        )?);
    }
    this.get("options")?.item(name)
}
