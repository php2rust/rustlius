//! `EntityFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Filter/EntityFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Filter\EntityFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, string $resourceClass, ?bool $multiple = null, ?array $fields = \
                 null): \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let resource_class = &args[1];
    let multiple = &args[2];
    let fields = &args[3];
    let filter = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
        "create",
        &[name, &Value::from("entity")],
    )?;
    filter.call(
        "setFormOptions",
        &[&Value::from(php_array!["class" => resource_class.clone()])],
    )?;
    if !fields.is_null() {
        filter.call(
            "setOptions",
            &[&Value::from(php_array!["fields" => fields.clone()])],
        )?;
    }
    if !multiple.is_null() {
        filter.call("addFormOption", &[&Value::from("multiple"), multiple])?;
    }
    Ok(filter)
}
