//! `UnresolvedDefaultShippingMethodException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Exception/UnresolvedDefaultShippingMethodException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Shipping\Exception\UnresolvedDefaultShippingMethodException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("Exception")
        .method("__construct()", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        "Exception",
        "__construct",
        &[&Value::from(
            "Default shipping method could not be resolved!",
        )],
    )?;
    Ok(Value::Null)
}
