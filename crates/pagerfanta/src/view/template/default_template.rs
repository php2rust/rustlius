//! `DefaultTemplate`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Template/DefaultTemplate.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Template\DefaultTemplate";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\Template\Template")
        .implements(&[r"Pagerfanta\View\Template\SequentialTemplateInterface"])
        .import(&[r"Pagerfanta\Position\Position"])
        .method("protected getDefaultOptions(): array", get_default_options)
        .method("container(): string", container)
        .method("page(int $page): string", page)
        .method(
            "pageWithText(int $page, string $text, ?string $rel = null): string",
            page_with_text,
        )
        .method(
            "private pageWithTextAndClass(\
                 int $page, string $text, string $class, ?string $rel = null): string",
            page_with_text_and_class,
        )
        .method(
            "private linkWithTextAndClass(\
                 string $href, string $text, string $class, ?string $rel = null): string",
            link_with_text_and_class,
        )
        .method("previousDisabled(): string", previous_disabled)
        .method("previousEnabled(int $page): string", previous_enabled)
        .method(
            "previousEnabledForPosition(Position $position): string",
            previous_enabled_for_position,
        )
        .method("nextDisabled(): string", next_disabled)
        .method("nextEnabled(int $page): string", next_enabled)
        .method(
            "nextEnabledForPosition(Position $position): string",
            next_enabled_for_position,
        )
        .method("first(): string", first)
        .method("last(int $page): string", last)
        .method("current(int $page): string", current)
        .method("separator(): string", separator)
        .method(
            "private generateSpan(string $class, int|string $page): string",
            generate_span,
        )
        .register();
}

/// `getDefaultOptions()`.
fn get_default_options(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["prev_message" => "Previous", "next_message" => "Next", "dots_message" => "&hellip;", "active_suffix" => "", "css_active_class" => "pagination__item--current-page", "css_container_class" => "pagination", "css_disabled_class" => "pagination__item--disabled", "css_dots_class" => "pagination__item--separator", "css_item_class" => "pagination__item", "css_prev_class" => "pagination__item--previous-page", "css_next_class" => "pagination__item--next-page", "container_template" => "<nav class=\"%s\">%%pages%%</nav>", "rel_previous" => "prev", "rel_next" => "next", "page_template" => "<a class=\"%class%\" href=\"%href%\"%rel%%attributes%>%text%</a>", "span_template" => "<span class=\"%class%\">%text%</span>"],
    ))
}

/// `container()`.
fn container(this: &Value, _: &[Value]) -> Outcome {
    php::sprintf(&[
        &this.call("option", &[&Value::from("container_template")])?,
        &this.call("option", &[&Value::from("css_container_class")])?,
    ])
}

/// `page()`.
fn page(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    this.call("pageWithText", &[page, &php::strval(page)?])
}

/// `pageWithText()`.
fn page_with_text(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let text = &args[1];
    let rel = &args[2];
    this.call(
        "renderPageLink",
        &[&Value::from("page"), page, &{
            let this = this.clone();
            let page = page.clone();
            let text = text.clone();
            let rel = rel.clone();
            php::closure(move |_| {
                let this = &this;
                this.call(
                    "pageWithTextAndClass",
                    &[&page, &text, &Value::from(""), &rel],
                )
            })
        }],
    )
}

/// `pageWithTextAndClass()`.
fn page_with_text_and_class(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let text = &args[1];
    let class = &args[2];
    let rel = &args[3];
    this.call(
        "linkWithTextAndClass",
        &[&this.call("generateRoute", &[page])?, text, class, rel],
    )
}

/// `linkWithTextAndClass()`.
fn link_with_text_and_class(this: &Value, args: &[Value]) -> Outcome {
    let href = &args[0];
    let text = &args[1];
    let class = &args[2];
    let rel = &args[3];
    let mut replace = Value::from(php_array![
        php::trim(&[&php::concat(&[
            &this.call("option", &[&Value::from("css_item_class")])?,
            &Value::from(" "),
            class
        ])?])?,
        href.clone(),
        text.clone()
    ]);
    php::assign(
        &mut replace,
        &[None],
        if rel.is_truthy() {
            php::sprintf(&[&Value::from(" rel=\"%s\""), rel])?
        } else {
            "".into()
        },
    )?;
    php::assign(
        &mut replace,
        &[None],
        this.call("renderLinkAttributes", &[])?,
    )?;
    php::str_replace(&[
        &Value::from(php_array![
            "%class%",
            "%href%",
            "%text%",
            "%rel%",
            "%attributes%"
        ]),
        &replace,
        &this.call("option", &[&Value::from("page_template")])?,
    ])
}

/// `previousDisabled()`.
fn previous_disabled(this: &Value, _: &[Value]) -> Outcome {
    let class = php::trim(&[&php::implode(&[
        &Value::from(" "),
        &Value::from(php_array![
            this.call("option", &[&Value::from("css_item_class")])?,
            this.call("option", &[&Value::from("css_prev_class")])?,
            this.call("option", &[&Value::from("css_disabled_class")])?
        ]),
    ])?])?;
    this.call(
        "generateSpan",
        &[
            &class,
            &this.call("option", &[&Value::from("prev_message")])?,
        ],
    )
}

/// `previousEnabled()`.
fn previous_enabled(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    this.call(
        "renderPageLink",
        &[&Value::from("previous"), page, &{
            let this = this.clone();
            let page = page.clone();
            php::closure(move |_| {
                let this = &this;
                this.call(
                    "pageWithTextAndClass",
                    &[
                        &page,
                        &this.call("option", &[&Value::from("prev_message")])?,
                        &this.call("option", &[&Value::from("css_prev_class")])?,
                        &this.call("option", &[&Value::from("rel_previous")])?,
                    ],
                )
            })
        }],
    )
}

/// `previousEnabledForPosition()`.
fn previous_enabled_for_position(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    this.call(
        "renderLink",
        &[&Value::from("previous"), position, &{
            let this = this.clone();
            let position = position.clone();
            php::closure(move |_| {
                let this = &this;
                this.call(
                    "linkWithTextAndClass",
                    &[
                        &this.call("generateRouteForPosition", &[&position])?,
                        &this.call("option", &[&Value::from("prev_message")])?,
                        &this.call("option", &[&Value::from("css_prev_class")])?,
                        &this.call("option", &[&Value::from("rel_previous")])?,
                    ],
                )
            })
        }],
    )
}

/// `nextDisabled()`.
fn next_disabled(this: &Value, _: &[Value]) -> Outcome {
    let class = php::trim(&[&php::implode(&[
        &Value::from(" "),
        &Value::from(php_array![
            this.call("option", &[&Value::from("css_item_class")])?,
            this.call("option", &[&Value::from("css_next_class")])?,
            this.call("option", &[&Value::from("css_disabled_class")])?
        ]),
    ])?])?;
    this.call(
        "generateSpan",
        &[
            &class,
            &this.call("option", &[&Value::from("next_message")])?,
        ],
    )
}

/// `nextEnabled()`.
fn next_enabled(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    this.call(
        "renderPageLink",
        &[&Value::from("next"), page, &{
            let this = this.clone();
            let page = page.clone();
            php::closure(move |_| {
                let this = &this;
                this.call(
                    "pageWithTextAndClass",
                    &[
                        &page,
                        &this.call("option", &[&Value::from("next_message")])?,
                        &this.call("option", &[&Value::from("css_next_class")])?,
                        &this.call("option", &[&Value::from("rel_next")])?,
                    ],
                )
            })
        }],
    )
}

/// `nextEnabledForPosition()`.
fn next_enabled_for_position(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    this.call(
        "renderLink",
        &[&Value::from("next"), position, &{
            let this = this.clone();
            let position = position.clone();
            php::closure(move |_| {
                let this = &this;
                this.call(
                    "linkWithTextAndClass",
                    &[
                        &this.call("generateRouteForPosition", &[&position])?,
                        &this.call("option", &[&Value::from("next_message")])?,
                        &this.call("option", &[&Value::from("css_next_class")])?,
                        &this.call("option", &[&Value::from("rel_next")])?,
                    ],
                )
            })
        }],
    )
}

/// `first()`.
fn first(this: &Value, _: &[Value]) -> Outcome {
    this.call("page", &[&Value::from(1)])
}

/// `last()`.
fn last(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    this.call("page", &[page])
}

/// `current()`.
fn current(this: &Value, args: &[Value]) -> Outcome {
    let page = &args[0];
    let class = php::trim(&[&php::implode(&[
        &Value::from(" "),
        &Value::from(php_array![
            this.call("option", &[&Value::from("css_item_class")])?,
            this.call("option", &[&Value::from("css_active_class")])?
        ]),
    ])?])?;
    let text = php::trim(&[&php::concat(&[
        page,
        &Value::from(" "),
        &this.call("option", &[&Value::from("active_suffix")])?,
    ])?])?;
    this.call("generateSpan", &[&class, &text])
}

/// `separator()`.
fn separator(this: &Value, _: &[Value]) -> Outcome {
    let class = php::trim(&[&php::implode(&[
        &Value::from(" "),
        &Value::from(php_array![
            this.call("option", &[&Value::from("css_item_class")])?,
            this.call("option", &[&Value::from("css_dots_class")])?
        ]),
    ])?])?;
    this.call(
        "generateSpan",
        &[
            &class,
            &this.call("option", &[&Value::from("dots_message")])?,
        ],
    )
}

/// `generateSpan()`.
fn generate_span(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    let page = &args[1];
    php::str_replace(&[
        &Value::from(php_array!["%class%", "%text%"]),
        &Value::from(php_array![class.clone(), php::strval(page)?]),
        &this.call("option", &[&Value::from("span_template")])?,
    ])
}
