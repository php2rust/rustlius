//! `SendOrderConfirmation`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout/SendOrderConfirmation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Checkout\SendOrderConfirmation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $orderToken")
        .method("__construct(string $orderToken)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderToken", args[0].clone())?;
    Ok(Value::Null)
}
