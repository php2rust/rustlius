//! `MoneyFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Filter/MoneyFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Filter\MoneyFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, string $currencyCode, ?int $scale = null): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let currency_code = &args[1];
    let mut scale = args[2].clone();
    let filter = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
        "create",
        &[name, &Value::from("money")],
    )?;
    scale = match scale.clone() {
        Value::Null => Value::from(2),
        value => value,
    };
    filter.call(
        "setFormOptions",
        &[&Value::from(php_array!["scale" => scale.clone()])],
    )?;
    filter.call(
        "setOptions",
        &[&Value::from(
            php_array!["currency_field" => currency_code.clone(), "scale" => scale.clone()],
        )],
    )?;
    Ok(filter)
}
