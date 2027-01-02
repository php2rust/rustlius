//! `WriteResourceException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/WriteResourceException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\WriteResourceException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\RuntimeException")
        .import(&["Throwable"])
        .property("private readonly ?string $resourceName")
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
    let message = &args[1];
    let code = &args[2];
    let previous = &args[3];
    this.call_of(
        r"Sylius\Resource\Exception\RuntimeException",
        "__construct",
        &[message, code, previous],
    )?;
    Ok(Value::Null)
}
