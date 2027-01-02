//! `TwitterBootstrap5Template`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Template/TwitterBootstrap5Template.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Template\TwitterBootstrap5Template";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\Template\TwitterBootstrap4Template")
        .method("protected getDefaultOptions(): array", get_default_options)
        .register();
}

/// `getDefaultOptions()`.
fn get_default_options(this: &Value, _: &[Value]) -> Outcome {
    php::array_merge(&[
        &php::unpacked(&this.call_of(
            r"Pagerfanta\View\Template\TwitterBootstrap4Template",
            "getDefaultOptions",
            &[],
        )?)?,
        &php::unpacked(&Value::from(
            php_array!["active_suffix" => "<span class=\"visually-hidden\">(current)</span>"],
        ))?,
    ])
}
