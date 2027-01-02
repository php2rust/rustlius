//! `StorageUnavailableException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/StorageUnavailableException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\StorageUnavailableException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\RuntimeException")
        .method(
            r"__construct(string $message = '', ?\Exception $previous = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous = &args[1];
    this.call_of(
        r"Sylius\Resource\Exception\RuntimeException",
        "__construct",
        &[message, &Value::from(0), previous],
    )?;
    Ok(Value::Null)
}
