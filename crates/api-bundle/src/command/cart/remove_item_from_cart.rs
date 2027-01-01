//! `RemoveItemFromCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart/RemoveItemFromCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Cart\RemoveItemFromCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $orderTokenValue")
        .property("readonly mixed $itemId")
        .method(
            "__construct(string $orderTokenValue, mixed $itemId)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("itemId", args[1].clone())?;
    Ok(Value::Null)
}
