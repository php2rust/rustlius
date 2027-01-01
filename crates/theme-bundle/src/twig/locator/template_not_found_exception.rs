//! `TemplateNotFoundException`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Locator/TemplateNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .method("__construct(string $template, array $themes)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let themes = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("Could not find template \"%s\" using theme(s) \"%s\"."),
            template,
            &php::implode(&[
                &Value::from("\", \""),
                &php::array_map(&[
                    &php::closure(move |args| {
                        let theme = &args[0];
                        theme.call("getName", &[])
                    }),
                    themes,
                ])?,
            ])?,
        ])?],
    )?;
    Ok(Value::Null)
}
