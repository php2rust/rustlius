//! `DateTimeField`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Field/DateTimeField.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Field\DateTimeField";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, string $format = 'Y-m-d H:i:s', ?string $timezone = null): \
                 \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let format = &args[1];
    let timezone = &args[2];
    let mut options = Value::from(php_array!["format" => format.clone()]);
    if !timezone.is_null() {
        php::assign(&mut options, &[Some("timezone".into())], timezone.clone())?;
    }
    call_static(
        r"Sylius\Bundle\GridBundle\Builder\Field\Field",
        "create",
        &[name, &Value::from("datetime")],
    )?
    .call("withOptions", &[&options])
}
