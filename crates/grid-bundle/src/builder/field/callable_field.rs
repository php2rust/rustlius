//! `CallableField`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Field/CallableField.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Field\CallableField";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, callable $callable, bool $htmlspecialchars = true): \
                 \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            create,
        )
        .method(
            "static createForService(\
                 string $name, string $service, ?string $method = null, bool $htmlspecialchars \
                 = true): \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            create_for_service,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let callable = &args[1];
    let htmlspecialchars = &args[2];
    call_static(
        r"Sylius\Bundle\GridBundle\Builder\Field\Field",
        "create",
        &[name, &Value::from("callable")],
    )?
    .call("setOption", &[&Value::from("callable"), callable])?
    .call(
        "setOption",
        &[&Value::from("htmlspecialchars"), htmlspecialchars],
    )
}

/// `createForService()`.
fn create_for_service(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let service = &args[1];
    let method = &args[2];
    let htmlspecialchars = &args[3];
    let field = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Field\Field",
        "create",
        &[name, &Value::from("callable")],
    )?
    .call("setOption", &[&Value::from("service"), service])?
    .call(
        "setOption",
        &[&Value::from("htmlspecialchars"), htmlspecialchars],
    )?;
    if !method.is_null() {
        field.call("setOption", &[&Value::from("method"), method])?;
    }
    Ok(field)
}
