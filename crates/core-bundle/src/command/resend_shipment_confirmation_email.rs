//! `ResendShipmentConfirmationEmail`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/ResendShipmentConfirmationEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Command\ResendShipmentConfirmationEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly mixed $shipmentId")
        .method("__construct(mixed $shipmentId)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shipmentId", args[0].clone())?;
    Ok(Value::Null)
}
