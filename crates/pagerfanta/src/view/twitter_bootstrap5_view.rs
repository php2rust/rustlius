//! `TwitterBootstrap5View`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/TwitterBootstrap5View.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\TwitterBootstrap5View";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\TwitterBootstrapView")
        .import(&[r"Pagerfanta\View\Template\TemplateInterface"])
        .method(
            "protected createDefaultTemplate(): TemplateInterface",
            create_default_template,
        )
        .method("getName(): string", get_name)
        .register();
}

/// `createDefaultTemplate()`.
fn create_default_template(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Pagerfanta\View\Template\TwitterBootstrap5Template", &[])
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("twitter_bootstrap5".into())
}
