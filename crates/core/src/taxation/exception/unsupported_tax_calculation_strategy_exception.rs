//! `UnsupportedTaxCalculationStrategyException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation/Exception/UnsupportedTaxCalculationStrategyException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Taxation\Exception\UnsupportedTaxCalculationStrategyException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&Value::from("Unsupported tax calculation strategy!")],
    )?;
    Ok(Value::Null)
}
