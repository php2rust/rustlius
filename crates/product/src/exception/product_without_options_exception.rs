//! `ProductWithoutOptionsException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Exception/ProductWithoutOptionsException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Exception\ProductWithoutOptionsException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .import(&["Exception"])
        .method(
            "__construct(?Exception $previousException = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let previous_exception = &args[0];
    this.call_of(
        "Exception",
        "__construct",
        &[
            &Value::from("Cannot generate variants for a product without options."),
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}
