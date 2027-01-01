//! `ShippingDateAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Assigner/ShippingDateAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Assigner\ShippingDateAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShippingBundle\Assigner\ShippingDateAssignerInterface"])
        .import(&[
            r"Sylius\Component\Shipping\Model\ShipmentInterface",
            r"Symfony\Component\Clock\ClockInterface",
        ])
        .property("private ClockInterface $clock")
        .method("__construct(ClockInterface $clock)", constructor)
        .method("assign(ShipmentInterface $shipment): void", assign)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("clock", args[0].clone())?;
    Ok(Value::Null)
}

/// `assign()`.
fn assign(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    shipment.call(
        "setShippedAt",
        &[&call_static(
            "DateTime",
            "createFromImmutable",
            &[&this.get("clock")?.call("now", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}
