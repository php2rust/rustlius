//! `ShipmentUnit`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Model/ShipmentUnit.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Model\ShipmentUnit";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Shipping\Model\ShipmentUnitInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .property("protected $id")
        .property("protected $shipment")
        .property("protected $shippable")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getShipment(): ?ShipmentInterface", "shipment")
        .setter(
            "setShipment(?ShipmentInterface $shipment): void",
            "shipment",
        )
        .getter("getShippable(): ?ShippableInterface", "shippable")
        .setter(
            "setShippable(?ShippableInterface $shippable): void",
            "shippable",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getId", &[])?)
}
