//! `DefaultView`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/DefaultView.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\DefaultView";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\TemplateView")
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
    construct(r"Pagerfanta\View\Template\DefaultTemplate", &[])
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("default".into())
}
