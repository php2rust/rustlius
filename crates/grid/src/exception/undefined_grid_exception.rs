//! `UndefinedGridException`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Exception/UndefinedGridException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Exception\UndefinedGridException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("InvalidArgumentException")
        .method("__construct($code)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.call_of(
        "InvalidArgumentException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from("Grid \"%s\" does not exist."),
            code,
        ])?],
    )?;
    Ok(Value::Null)
}
