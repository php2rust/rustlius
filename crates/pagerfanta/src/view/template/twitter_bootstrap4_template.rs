//! `TwitterBootstrap4Template`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Template/TwitterBootstrap4Template.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Template\TwitterBootstrap4Template";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\Template\TwitterBootstrap3Template")
        .method(
            "protected linkLi(string $class, string $href, $text, ?string $rel = null): string",
            link_li,
        )
        .method("protected spanLi(string $class, $text): string", span_li)
        .register();
}

/// `linkLi()`.
fn link_li(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    let href = &args[1];
    let text = &args[2];
    let mut rel = args[3].clone();
    let li_class = php::implode(&[
        &Value::from(" "),
        &php::array_filter(&[&Value::from(php_array!["page-item", class.clone()])])?,
    ])?;
    rel = if rel.is_truthy() {
        php::sprintf(&[&Value::from(" rel=\"%s\""), &rel])?
    } else {
        "".into()
    };
    php::sprintf(&[
        &Value::from("<li class=\"%s\"><a class=\"page-link\" href=\"%s\"%s%s>%s</a></li>"),
        &li_class,
        href,
        &rel,
        &this.call("renderLinkAttributes", &[])?,
        text,
    ])
}

/// `spanLi()`.
fn span_li(_: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    let text = &args[1];
    let li_class = php::implode(&[
        &Value::from(" "),
        &php::array_filter(&[&Value::from(php_array!["page-item", class.clone()])])?,
    ])?;
    php::sprintf(&[
        &Value::from("<li class=\"%s\"><span class=\"page-link\">%s</span></li>"),
        &li_class,
        text,
    ])
}
