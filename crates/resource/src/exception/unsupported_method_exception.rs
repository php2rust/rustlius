//! `UnsupportedMethodException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/UnsupportedMethodException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\UnsupportedMethodException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\Exception")
        .method("__construct(string $methodName)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let method_name = &args[0];
    this.call_of(
        r"Sylius\Resource\Exception\Exception",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("The method \"%s\" is not supported."),
            method_name,
        ])?],
    )?;
    Ok(Value::Null)
}
