//! `ExistsFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Filter/ExistsFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Filter\ExistsFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, ?string $field = null): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let field = &args[1];
    let filter = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
        "create",
        &[name, &Value::from("exists")],
    )?;
    if !field.is_null() {
        filter.call(
            "setOptions",
            &[&Value::from(php_array!["field" => field.clone()])],
        )?;
    }
    Ok(filter)
}
