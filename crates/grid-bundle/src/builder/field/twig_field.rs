//! `TwigField`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Field/TwigField.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Field\TwigField";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, string $template): \
                 \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let template = &args[1];
    call_static(
        r"Sylius\Bundle\GridBundle\Builder\Field\Field",
        "create",
        &[name, &Value::from("twig")],
    )?
    .call(
        "withOptions",
        &[&Value::from(php_array!["template" => template.clone()])],
    )
}
