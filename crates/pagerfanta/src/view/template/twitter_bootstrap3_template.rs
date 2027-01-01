//! `TwitterBootstrap3Template`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Template/TwitterBootstrap3Template.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Template\TwitterBootstrap3Template";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\Template\TwitterBootstrapTemplate")
        .method("protected getDefaultOptions(): array", get_default_options)
        .register();
}

/// `getDefaultOptions()`.
fn get_default_options(this: &Value, _: &[Value]) -> Outcome {
    php::array_merge(&[
        &php::to_array(&this.call_of(
            r"Pagerfanta\View\Template\TwitterBootstrapTemplate",
            "getDefaultOptions",
            &[],
        )?)?,
        &php::to_array(&Value::from(
            php_array!["active_suffix" => "<span class=\"sr-only\">(current)</span>", "container_template" => "<ul class=\"%s\">%%pages%%</ul>"],
        ))?,
    ])
}
