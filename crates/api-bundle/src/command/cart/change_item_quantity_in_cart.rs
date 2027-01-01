//! `ChangeItemQuantityInCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart/ChangeItemQuantityInCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Cart\ChangeItemQuantityInCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $orderTokenValue")
        .property("readonly mixed $orderItemId")
        .property("readonly int $quantity")
        .method(
            "__construct(string $orderTokenValue, mixed $orderItemId, int $quantity)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    this.set("orderItemId", args[1].clone())?;
    this.set("quantity", args[2].clone())?;
    Ok(Value::Null)
}
