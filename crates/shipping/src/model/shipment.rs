//! `Shipment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Model/Shipment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Model\Shipment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Shipping\Model\ShipmentInterface",
            "Stringable",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Component\Shipping\Model\ShippingSubjectInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[
            "DateTimeInterface",
            r"Doctrine\Common\Collections\Collection",
        ])
        .property("protected $id")
        .property("protected $state = 'cart'")
        .property("protected $method")
        .property("protected $units")
        .property("protected $tracking")
        .property("protected $shippedAt")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getState(): ?string", "state")
        .setter("setState(?string $state): void", "state")
        .getter("getMethod(): ?ShippingMethodInterface", "method")
        .setter(
            "setMethod(?ShippingMethodInterface $method): void",
            "method",
        )
        .getter("getUnits(): Collection", "units")
        .contains("hasUnit(ShipmentUnitInterface $unit): bool", "units")
        .method("addUnit(ShipmentUnitInterface $unit): void", add_unit)
        .method("removeUnit(ShipmentUnitInterface $unit): void", remove_unit)
        .getter("getTracking(): ?string", "tracking")
        .setter("setTracking(?string $tracking): void", "tracking")
        .method("isTracked(): bool", is_tracked)
        .method("getShippables(): Collection", get_shippables)
        .method("getShippingWeight(): float", get_shipping_weight)
        .method("getShippingVolume(): float", get_shipping_volume)
        .method("getShippingUnitCount(): int", get_shipping_unit_count)
        .method("getShippingUnitTotal(): int", get_shipping_unit_total)
        .getter("getShippedAt(): ?DateTimeInterface", "shippedAt")
        .setter(
            "setShippedAt(?DateTimeInterface $shippedAt): void",
            "shippedAt",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("units", collection::empty())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getId", &[])?)
}

/// `addUnit()`.
fn add_unit(this: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    if !this.call("hasUnit", &[unit])?.is_truthy() {
        unit.call("setShipment", &[this])?;
        this.get("units")?.call("add", &[unit])?;
    }
    Ok(Value::Null)
}

/// `removeUnit()`.
fn remove_unit(this: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    if this.call("hasUnit", &[unit])?.is_truthy() {
        unit.call("setShipment", &[&Value::Null])?;
        this.get("units")?.call("removeElement", &[unit])?;
    }
    Ok(Value::Null)
}

/// `isTracked()`.
fn is_tracked(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("tracking")?.is_null()))
}

/// `getShippables()`.
fn get_shippables(this: &Value, _: &[Value]) -> Outcome {
    let shippables = collection::empty();
    for (_, unit) in this.get("units")?.pairs()? {
        let shippable = unit.call("getShippable", &[])?;
        if !shippables.call("contains", &[&shippable])?.is_truthy() {
            shippables.call("add", &[&shippable])?;
        }
    }
    Ok(shippables)
}

/// `getShippingWeight()`.
fn get_shipping_weight(this: &Value, _: &[Value]) -> Outcome {
    let mut weight = Value::from(0);
    for (_, unit) in this.get("units")?.pairs()? {
        weight = ops::add(
            &weight,
            &unit
                .call("getShippable", &[])?
                .call("getShippingWeight", &[])?,
        )?;
    }
    Ok(weight)
}

/// `getShippingVolume()`.
fn get_shipping_volume(this: &Value, _: &[Value]) -> Outcome {
    let mut volume = Value::from(0);
    for (_, unit) in this.get("units")?.pairs()? {
        volume = ops::add(
            &volume,
            &unit
                .call("getShippable", &[])?
                .call("getShippingVolume", &[])?,
        )?;
    }
    Ok(volume)
}

/// `getShippingUnitCount()`.
fn get_shipping_unit_count(this: &Value, _: &[Value]) -> Outcome {
    this.get("units")?.call("count", &[])
}

/// `getShippingUnitTotal()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_shipping_unit_total(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(0))
}
