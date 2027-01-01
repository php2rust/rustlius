//! `StringField`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Field/StringField.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Field\StringField";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            r"static create(string $name): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    call_static(
        r"Sylius\Bundle\GridBundle\Builder\Field\Field",
        "create",
        &[name, &Value::from("string")],
    )
}
