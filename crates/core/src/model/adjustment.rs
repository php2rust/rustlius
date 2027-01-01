//! `Adjustment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Adjustment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Adjustment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Order\Model\Adjustment")
        .implements(&[r"Sylius\Component\Core\Model\AdjustmentInterface"])
        .property("protected $shipment")
        .getter("getShipment(): ?ShipmentInterface", "shipment")
        .method(
            "setShipment(?ShipmentInterface $shipment): void",
            set_shipment,
        )
        .method(
            "static getAdjustmentTypeChoices(): array",
            get_adjustment_type_choices,
        )
        .register();
}

/// `setShipment()`.
fn set_shipment(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    if same(&this.get("shipment")?, shipment) {
        return Ok(Value::Null);
    }
    if !this.get("shipment")?.is_null() {
        this.get("shipment")?.call("removeAdjustment", &[this])?;
    }
    this.set("shipment", shipment.clone())?;
    if !shipment.is_null() {
        this.call(
            "setAdjustable",
            &[&this.get("shipment")?.call("getOrder", &[])?],
        )?;
    }
    Ok(Value::Null)
}

/// `getAdjustmentTypeChoices()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_adjustment_type_choices(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        "order_item_promotion",
        "order_promotion",
        "order_shipping_promotion",
        "order_unit_promotion",
        "shipping",
        "tax"
    ]))
}
