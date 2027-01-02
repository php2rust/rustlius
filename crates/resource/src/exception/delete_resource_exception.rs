//! `DeleteResourceException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/DeleteResourceException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\DeleteResourceException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\WriteResourceException")
        .import(&["Throwable"])
        .method(
            "__construct(\
                 ?string $resourceName = null, string $message = '', int $code = 0, ?Throwable \
                 $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let resource_name = &args[0];
    let mut message = args[1].clone();
    let code = &args[2];
    let previous = &args[3];
    if !message.is_truthy() {
        message = php::sprintf(&[
            &Value::from("Cannot delete, the %s is in use."),
            &match resource_name.clone() {
                Value::Null => "resource".into(),
                value => value,
            },
        ])?;
    }
    this.call_of(
        r"Sylius\Resource\Exception\WriteResourceException",
        "__construct",
        &[resource_name, &message, code, previous],
    )?;
    Ok(Value::Null)
}
