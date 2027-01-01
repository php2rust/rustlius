//! `SelectFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Filter/SelectFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, array $choices, ?bool $multiple = null, ?string $field = null): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let choices = &args[1];
    let multiple = &args[2];
    let field = &args[3];
    let filter = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
        "create",
        &[name, &Value::from("select")],
    )?;
    filter.call(
        "setFormOptions",
        &[&Value::from(php_array!["choices" => choices.clone()])],
    )?;
    if !field.is_null() {
        filter.call(
            "setOptions",
            &[&Value::from(php_array!["field" => field.clone()])],
        )?;
    }
    if !multiple.is_null() {
        filter.call("addFormOption", &[&Value::from("multiple"), multiple])?;
    }
    Ok(filter)
}
