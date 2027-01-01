//! `ResendOrderConfirmationEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/ResendOrderConfirmationEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Command\ResendOrderConfirmationEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly string $orderTokenValue")
        .method("__construct(string $orderTokenValue)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderTokenValue", args[0].clone())?;
    Ok(Value::Null)
}
