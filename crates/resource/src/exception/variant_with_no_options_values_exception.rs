//! `VariantWithNoOptionsValuesException`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Exception/VariantWithNoOptionsValuesException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Exception\VariantWithNoOptionsValuesException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Exception\Exception")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Resource\Exception\Exception",
        "__construct",
        &[&Value::from(
            "sylius.product_variant.cannot_generate_variants",
        )],
    )?;
    Ok(Value::Null)
}
