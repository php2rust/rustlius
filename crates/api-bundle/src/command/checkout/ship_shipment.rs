//! `ShipShipment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout/ShipShipment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Checkout\ShipShipment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly mixed $shipmentId")
        .property("readonly ?string $trackingCode")
        .method(
            "__construct(mixed $shipmentId = null, ?string $trackingCode = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shipmentId", args[0].clone())?;
    this.set("trackingCode", args[1].clone())?;
    Ok(Value::Null)
}
