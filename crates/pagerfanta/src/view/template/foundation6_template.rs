//! `Foundation6Template`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Template/Foundation6Template.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Template\Foundation6Template";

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
        .method("previousDisabled(): string", previous_disabled)
        .method(
            "private previousDisabledClass(): string",
            previous_disabled_class,
        )
        .method("previousEnabled(int $page): string", previous_enabled)
        .method(
            "previousEnabledForPosition(Position $position): string",
            previous_enabled_for_position,
        )
        .method("nextDisabled(): string", next_disabled)
        .method("private nextDisabledClass(): string", next_disabled_class)
        .method("nextEnabled(int $page): string", next_enabled)
        .method(
            "nextEnabledForPosition(Position $position): string",
            next_enabled_for_position,
        )
        .method("first(): string", first)
        .method("last(int $page): string", last)
        .method("current(int $page): string", current)
        .method("separator(): string", separator)
        .method("protected li(string $class, int|string $text): string", li)
        .method(
            "protected linkLi(\
                 string $class, string $href, int|string $text, ?string $rel = null): string",
            link_li,
        )
        .register();
}

/// `getDefaultOptions()`.
fn get_default_options(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["prev_message" => "Previous", "next_message" => "Next", "dots_message" => "", "active_suffix" => "", "css_active_class" => "current", "css_container_class" => "pagination", "css_disabled_class" => "disabled", "css_dots_class" => "ellipsis", "css_item_class" => "", "css_prev_class" => "pagination-previous", "css_next_class" => "pagination-next", "container_template" => "<nav aria-label=\"Pagination\"><ul class=\"%s\">%%pages%%</ul></nav>", "rel_previous" => "prev", "rel_next" => "next"],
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
        "linkLi",
        &[class, &this.call("generateRoute", &[page])?, text, rel],
    )
}

/// `previousDisabled()`.
fn previous_disabled(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "li",
        &[
            &this.call("previousDisabledClass", &[])?,
            &this.call("option", &[&Value::from("prev_message")])?,
        ],
    )
}

/// `previousDisabledClass()`.
fn previous_disabled_class(this: &Value, _: &[Value]) -> Outcome {
    php::concat(&[
        &this.call("option", &[&Value::from("css_prev_class")])?,
        &Value::from(" "),
        &this.call("option", &[&Value::from("css_disabled_class")])?,
    ])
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
                    "linkLi",
                    &[
                        &this.call("option", &[&Value::from("css_prev_class")])?,
                        &this.call("generateRouteForPosition", &[&position])?,
                        &this.call("option", &[&Value::from("prev_message")])?,
                        &this.call("option", &[&Value::from("rel_previous")])?,
                    ],
                )
            })
        }],
    )
}

/// `nextDisabled()`.
fn next_disabled(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "li",
        &[
            &this.call("nextDisabledClass", &[])?,
            &this.call("option", &[&Value::from("next_message")])?,
        ],
    )
}

/// `nextDisabledClass()`.
fn next_disabled_class(this: &Value, _: &[Value]) -> Outcome {
    php::concat(&[
        &this.call("option", &[&Value::from("css_next_class")])?,
        &Value::from(" "),
        &this.call("option", &[&Value::from("css_disabled_class")])?,
    ])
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
                    "linkLi",
                    &[
                        &this.call("option", &[&Value::from("css_next_class")])?,
                        &this.call("generateRouteForPosition", &[&position])?,
                        &this.call("option", &[&Value::from("next_message")])?,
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
    let text = php::trim(&[&php::concat(&[
        page,
        &Value::from(" "),
        &this.call("option", &[&Value::from("active_suffix")])?,
    ])?])?;
    this.call(
        "li",
        &[
            &this.call("option", &[&Value::from("css_active_class")])?,
            &text,
        ],
    )
}

/// `separator()`.
fn separator(this: &Value, _: &[Value]) -> Outcome {
    let li_class = php::sprintf(&[
        &Value::from(" class=\"%s\""),
        &php::trim(&[&php::concat(&[
            &this.call("option", &[&Value::from("css_item_class")])?,
            &Value::from(" "),
            &this.call("option", &[&Value::from("css_dots_class")])?,
        ])?])?,
    ])?;
    php::sprintf(&[
        &Value::from("<li aria-hidden=\"true\"%s>%s</li>"),
        &li_class,
        &this.call("option", &[&Value::from("dots_message")])?,
    ])
}

/// `li()`.
fn li(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    let text = &args[1];
    let li_class = php::sprintf(&[
        &Value::from(" class=\"%s\""),
        &php::trim(&[&php::concat(&[
            &this.call("option", &[&Value::from("css_item_class")])?,
            &Value::from(" "),
            class,
        ])?])?,
    ])?;
    php::sprintf(&[&Value::from("<li%s>%s</li>"), &li_class, text])
}

/// `linkLi()`.
fn link_li(this: &Value, args: &[Value]) -> Outcome {
    let mut class = args[0].clone();
    let href = &args[1];
    let text = &args[2];
    let rel = &args[3];
    class = php::trim(&[&php::concat(&[
        &this.call("option", &[&Value::from("css_item_class")])?,
        &Value::from(" "),
        &class,
    ])?])?;
    let li_class = if same(&Value::from(""), &class) {
        "".into()
    } else {
        php::sprintf(&[&Value::from(" class=\"%s\""), &class])?
    };
    let item_rel = if rel.is_truthy() {
        php::sprintf(&[&Value::from(" rel=\"%s\""), rel])?
    } else {
        "".into()
    };
    php::sprintf(&[
        &Value::from("<li%s><a href=\"%s\"%s%s>%s</a></li>"),
        &li_class,
        href,
        &item_rel,
        &this.call("renderLinkAttributes", &[])?,
        text,
    ])
}
