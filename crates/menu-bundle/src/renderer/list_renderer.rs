//! `ListRenderer`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Renderer/ListRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Renderer\ListRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Knp\Menu\Renderer\Renderer")
        .implements(&[r"Knp\Menu\Renderer\RendererInterface"])
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Knp\Menu\Matcher\MatcherInterface",
        ])
        .property("protected MatcherInterface $matcher")
        .property("protected array $defaultOptions")
        .method(
            "__construct(\
                 MatcherInterface $matcher, array $defaultOptions = [], ?string $charset = \
                 null)",
            constructor,
        )
        .method(
            "render(ItemInterface $item, array $options = []): string",
            render,
        )
        .method(
            "protected renderList(ItemInterface $item, array $attributes, array $options): string",
            render_list,
        )
        .method(
            "protected renderChildren(ItemInterface $item, array $options): string",
            render_children,
        )
        .method(
            "protected renderItem(ItemInterface $item, array $options): string",
            render_item,
        )
        .method(
            "protected renderLink(ItemInterface $item, array $options = []): string",
            render_link,
        )
        .method(
            "protected renderLinkElement(ItemInterface $item, array $options): string",
            render_link_element,
        )
        .method(
            "protected renderSpanElement(ItemInterface $item, array $options): string",
            render_span_element,
        )
        .method(
            "protected renderLabel(ItemInterface $item, array $options): string",
            render_label,
        )
        .method(
            "protected format(string $html, string $type, int $level, array $options): string",
            format,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("matcher", args[0].clone())?;
    this.set("defaultOptions", args[1].clone())?;
    let default_options = &args[1];
    let charset = &args[2];
    this.set("defaultOptions", php::array_merge(&[&Value::from(php_array!["depth" => Value::Null, "matchingDepth" => Value::Null, "currentAsLink" => true, "currentClass" => "current", "ancestorClass" => "current_ancestor", "firstClass" => "first", "lastClass" => "last", "compressed" => false, "allow_safe_labels" => false, "clear_matcher" => true, "leaf_class" => Value::Null, "branch_class" => Value::Null]), default_options])?)?;
    this.call_of(r"Knp\Menu\Renderer\Renderer", "__construct", &[charset])?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let mut options = args[1].clone();
    options = php::array_merge(&[&this.get("defaultOptions")?, &options])?;
    let html = this.call(
        "renderList",
        &[item, &item.call("getChildrenAttributes", &[])?, &options],
    )?;
    if options.item(&Value::from("clear_matcher"))?.is_truthy() {
        this.get("matcher")?.call("clear", &[])?;
    }
    Ok(html)
}

/// `renderList()`.
fn render_list(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let attributes = &args[1];
    let options = &args[2];
    if same(&Value::from(0), &options.item(&Value::from("depth"))?)
        || !item.call("hasChildren", &[])?.is_truthy()
        || !item.call("getDisplayChildren", &[])?.is_truthy()
    {
        return Ok("".into());
    }
    let mut html = this.call(
        "format",
        &[
            &php::concat(&[
                &Value::from("<ul"),
                &this.call("renderHtmlAttributes", &[attributes])?,
                &Value::from(">"),
            ])?,
            &Value::from("ul"),
            &item.call("getLevel", &[])?,
            options,
        ],
    )?;
    html = php::concat(&[&html, &this.call("renderChildren", &[item, options])?])?;
    html = php::concat(&[
        &html,
        &this.call(
            "format",
            &[
                &Value::from("</ul>"),
                &Value::from("ul"),
                &item.call("getLevel", &[])?,
                options,
            ],
        )?,
    ])?;
    Ok(html)
}

/// `renderChildren()`.
fn render_children(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let mut options = args[1].clone();
    if !options.item(&Value::from("depth"))?.is_null() {
        {
            let value = ops::sub(&options.item(&Value::from("depth"))?, &Value::from(1))?;
            php::assign(&mut options, &[Some("depth".into())], value)?;
        }
    }
    if !options.item(&Value::from("matchingDepth"))?.is_null()
        && ops::less(
            &Value::from(0),
            &options.item(&Value::from("matchingDepth"))?,
        )
    {
        {
            let value = ops::sub(
                &options.item(&Value::from("matchingDepth"))?,
                &Value::from(1),
            )?;
            php::assign(&mut options, &[Some("matchingDepth".into())], value)?;
        }
    }
    let mut html = "".into();
    for (_, child) in item.call("getChildren", &[])?.pairs()? {
        html = php::concat(&[&html, &this.call("renderItem", &[&child, &options])?])?;
    }
    Ok(html)
}

/// `renderItem()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn render_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    if !item.call("isDisplayed", &[])?.is_truthy() {
        return Ok("".into());
    }
    let mut class = php::to_array(&item.call("getAttribute", &[&Value::from("class")])?)?;
    if this.get("matcher")?.call("isCurrent", &[item])?.is_truthy() {
        php::assign(
            &mut class,
            &[None],
            options.item(&Value::from("currentClass"))?,
        )?;
    } else if this
        .get("matcher")?
        .call(
            "isAncestor",
            &[item, &options.item(&Value::from("matchingDepth"))?],
        )?
        .is_truthy()
    {
        php::assign(
            &mut class,
            &[None],
            options.item(&Value::from("ancestorClass"))?,
        )?;
    }
    if item.call("actsLikeFirst", &[])?.is_truthy() {
        php::assign(
            &mut class,
            &[None],
            options.item(&Value::from("firstClass"))?,
        )?;
    }
    if item.call("actsLikeLast", &[])?.is_truthy() {
        php::assign(
            &mut class,
            &[None],
            options.item(&Value::from("lastClass"))?,
        )?;
    }
    if !same(&Value::from(0), &options.item(&Value::from("depth"))?)
        && item.call("hasChildren", &[])?.is_truthy()
    {
        if !options.item(&Value::from("branch_class"))?.is_null()
            && item.call("getDisplayChildren", &[])?.is_truthy()
        {
            php::assign(
                &mut class,
                &[None],
                options.item(&Value::from("branch_class"))?,
            )?;
        }
    } else if !options.item(&Value::from("leaf_class"))?.is_null() {
        php::assign(
            &mut class,
            &[None],
            options.item(&Value::from("leaf_class"))?,
        )?;
    }
    let mut attributes = item.call("getAttributes", &[])?;
    if class.is_truthy() {
        php::assign(
            &mut attributes,
            &[Some("class".into())],
            php::implode(&[&Value::from(" "), &class])?,
        )?;
    }
    let mut html = this.call(
        "format",
        &[
            &php::concat(&[
                &Value::from("<li"),
                &this.call("renderHtmlAttributes", &[&attributes])?,
                &Value::from(">"),
            ])?,
            &Value::from("li"),
            &item.call("getLevel", &[])?,
            options,
        ],
    )?;
    html = php::concat(&[&html, &this.call("renderLink", &[item, options])?])?;
    let mut children_class =
        php::to_array(&item.call("getChildrenAttribute", &[&Value::from("class")])?)?;
    php::assign(
        &mut children_class,
        &[None],
        php::concat(&[&Value::from("menu_level_"), &item.call("getLevel", &[])?])?,
    )?;
    let mut children_attributes = item.call("getChildrenAttributes", &[])?;
    php::assign(
        &mut children_attributes,
        &[Some("class".into())],
        php::implode(&[&Value::from(" "), &children_class])?,
    )?;
    html = php::concat(&[
        &html,
        &this.call("renderList", &[item, &children_attributes, options])?,
    ])?;
    html = php::concat(&[
        &html,
        &this.call(
            "format",
            &[
                &Value::from("</li>"),
                &Value::from("li"),
                &item.call("getLevel", &[])?,
                options,
            ],
        )?,
    ])?;
    Ok(html)
}

/// `renderLink()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
#[expect(clippy::needless_late_init, reason = "the same steps as in PHP")]
fn render_link(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    let text;
    if !item.call("getUri", &[])?.is_null()
        && (!this.get("matcher")?.call("isCurrent", &[item])?.is_truthy()
            || options.item(&Value::from("currentAsLink"))?.is_truthy())
    {
        text = this.call("renderLinkElement", &[item, options])?;
    } else {
        text = this.call("renderSpanElement", &[item, options])?;
    }
    this.call(
        "format",
        &[
            &text,
            &Value::from("link"),
            &item.call("getLevel", &[])?,
            options,
        ],
    )
}

/// `renderLinkElement()`.
fn render_link_element(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    php::assert(&[&Value::from(!item.call("getUri", &[])?.is_null())])?;
    php::sprintf(&[
        &Value::from("<a href=\"%s\"%s>%s</a>"),
        &this.call("escape", &[&item.call("getUri", &[])?])?,
        &this.call(
            "renderHtmlAttributes",
            &[&item.call("getLinkAttributes", &[])?],
        )?,
        &this.call("renderLabel", &[item, options])?,
    ])
}

/// `renderSpanElement()`.
fn render_span_element(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    php::sprintf(&[
        &Value::from("<span%s>%s</span>"),
        &this.call(
            "renderHtmlAttributes",
            &[&item.call("getLabelAttributes", &[])?],
        )?,
        &this.call("renderLabel", &[item, options])?,
    ])
}

/// `renderLabel()`.
fn render_label(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    if options.item(&Value::from("allow_safe_labels"))?.is_truthy()
        && item
            .call(
                "getExtra",
                &[&Value::from("safe_label"), &Value::from(false)],
            )?
            .is_truthy()
    {
        return item.call("getLabel", &[]);
    }
    this.call("escape", &[&item.call("getLabel", &[])?])
}

/// `format()`.
fn format(_: &Value, args: &[Value]) -> Outcome {
    let html = &args[0];
    let type_ = &args[1];
    let level = &args[2];
    let options = &args[3];
    if options.item(&Value::from("compressed"))?.is_truthy() {
        return Ok(html.clone());
    }
    let mut spacing = Value::from(0);
    {
        let subject = type_.clone();
        if loose(&subject, &Value::from("ul")) || loose(&subject, &Value::from("link")) {
            spacing = ops::mul(level, &Value::from(4))?;
        } else if loose(&subject, &Value::from("li")) {
            spacing = ops::sub(&ops::mul(level, &Value::from(4))?, &Value::from(2))?;
        }
    }
    php::concat(&[
        &php::str_repeat(&[&Value::from(" "), &spacing])?,
        html,
        &Value::from("\n"),
    ])
}
