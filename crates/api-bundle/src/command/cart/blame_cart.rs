//! `BlameCart`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Cart/BlameCart.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Cart\BlameCart";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $shopUserEmail")
        .property("readonly string $orderTokenValue")
        .method(
            "__construct(string $shopUserEmail, string $orderTokenValue)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserEmail", args[0].clone())?;
    this.set("orderTokenValue", args[1].clone())?;
    Ok(Value::Null)
}
