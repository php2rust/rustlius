//! `StringFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Filter/StringFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, ?array $fields = null, $type = null): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let fields = &args[1];
    let type_ = &args[2];
    let filter = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
        "create",
        &[name, &Value::from("string")],
    )?;
    if !fields.is_null() {
        filter.call(
            "setOptions",
            &[&Value::from(php_array!["fields" => fields.clone()])],
        )?;
    }
    if !type_.is_null() {
        filter.call(
            "setFormOptions",
            &[&Value::from(php_array!["type" => type_.clone()])],
        )?;
    }
    Ok(filter)
}
