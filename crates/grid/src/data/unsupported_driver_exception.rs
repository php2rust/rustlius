//! `UnsupportedDriverException`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Data/UnsupportedDriverException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Data\UnsupportedDriverException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .method("__construct(string $name)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call_of(
        "InvalidArgumentException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("Grid data driver \"%s\" is not supported."),
            name,
        ])?],
    )?;
    Ok(Value::Null)
}
