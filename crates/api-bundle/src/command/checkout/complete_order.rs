//! `CompleteOrder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout/CompleteOrder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Checkout\CompleteOrder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $orderTokenValue")
        .property("readonly ?string $notes")
        .method(
            "__construct(string $orderTokenValue, ?string $notes = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("notes", args[1].clone())?;
    Ok(Value::Null)
}
