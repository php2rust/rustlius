//! `NotEnoughUnitsOnHoldException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory/Exception/NotEnoughUnitsOnHoldException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Inventory\Exception\NotEnoughUnitsOnHoldException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .method("__construct(string $variantName)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let variant_name = &args[0];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[&php::sprintf(&[
            &Value::from(
                "Not enough units to decrease on hold quantity from the inventory of a variant \
                 \"%s\".",
            ),
            variant_name,
        ])?],
    )?;
    Ok(Value::Null)
}
