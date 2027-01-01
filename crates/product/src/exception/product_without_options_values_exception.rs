//! `ProductWithoutOptionsValuesException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Exception/ProductWithoutOptionsValuesException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Exception\ProductWithoutOptionsValuesException";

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
            &Value::from("sylius.product_variant.cannot_generate_variants"),
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}
