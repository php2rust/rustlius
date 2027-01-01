//! `Foundation6View`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/Foundation6View.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\Foundation6View";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Pagerfanta\View\TemplateView")
        .import(&[r"Pagerfanta\View\Template\TemplateInterface"])
        .method(
            "protected createDefaultTemplate(): TemplateInterface",
            create_default_template,
        )
        .method(
            "protected getDefaultProximity(): int",
            get_default_proximity,
        )
        .method("getName(): string", get_name)
        .register();
}

/// `createDefaultTemplate()`.
fn create_default_template(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Pagerfanta\View\Template\Foundation6Template", &[])
}

/// `getDefaultProximity()`.
fn get_default_proximity(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(3))
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("foundation6".into())
}
