//! `ResourceDeleteException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Exception/ResourceDeleteException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Exception\ResourceDeleteException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .property("private ?string $resourceName")
        .method(
            "__construct(\
                 ?string $resourceName = null, string $message = '', int $code = 0, ?Throwable \
                 $previous = null)",
            constructor,
        )
        .getter("getResourceName(): ?string", "resourceName")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceName", args[0].clone())?;
    let resource_name = &args[0];
    let mut message = args[1].clone();
    let code = &args[2];
    let previous = &args[3];
    if !message.is_truthy() {
        message = php::sprintf(&[
            &Value::from("Cannot delete, the %s is in use."),
            resource_name,
        ])?;
    }
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&message, code, previous],
    )?;
    Ok(Value::Null)
}
