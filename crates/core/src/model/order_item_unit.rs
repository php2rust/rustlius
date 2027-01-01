//! `OrderItemUnit`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/OrderItemUnit.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\OrderItemUnit";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Order\Model\OrderItemUnit")
        .implements(&[
            r"Sylius\Component\Core\Model\OrderItemUnitInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Component\Shipping\Model\ShipmentUnitInterface",
            r"Sylius\Component\Inventory\Model\InventoryUnitInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[
            r"Sylius\Component\Inventory\Model\StockableInterface",
            r"Sylius\Component\Shipping\Model\ShippableInterface",
        ])
        .property("protected $shipment")
        .method("__construct(OrderItemInterface $orderItem)", constructor)
        .getter(
            r"getShipment(): ?\Sylius\Component\Shipping\Model\ShipmentInterface",
            "shipment",
        )
        .method(
            r"setShipment(?\Sylius\Component\Shipping\Model\ShipmentInterface $shipment): void",
            set_shipment,
        )
        .method("getStockable(): ?StockableInterface", get_stockable)
        .method("getShippable(): ?ShippableInterface", get_shippable)
        .method("getTaxTotal(): int", get_tax_total)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    this.call_of(
        r"Sylius\Component\Order\Model\OrderItemUnit",
        "__construct",
        &[order_item],
    )?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `setShipment()`.
fn set_shipment(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    assert::null_or_is_instance_of(&[
        shipment,
        &Value::from(r"Sylius\Component\Core\Model\ShipmentInterface"),
    ])?;
    this.set("shipment", shipment.clone())?;
    Ok(Value::Null)
}

/// `getStockable()`.
fn get_stockable(this: &Value, _: &[Value]) -> Outcome {
    assert::is_instance_of(&[
        &this.get("orderItem")?,
        &Value::from(r"Sylius\Component\Core\Model\OrderItemInterface"),
    ])?;
    this.get("orderItem")?.call("getVariant", &[])
}

/// `getShippable()`.
fn get_shippable(this: &Value, _: &[Value]) -> Outcome {
    assert::is_instance_of(&[
        &this.get("orderItem")?,
        &Value::from(r"Sylius\Component\Core\Model\OrderItemInterface"),
    ])?;
    this.get("orderItem")?.call("getVariant", &[])
}

/// `getTaxTotal()`.
fn get_tax_total(this: &Value, _: &[Value]) -> Outcome {
    let mut tax_total = Value::from(0);
    for (_, tax_adjustment) in this
        .call("getAdjustments", &[&Value::from("tax")])?
        .pairs()?
    {
        tax_total = ops::add(&tax_total, &tax_adjustment.call("getAmount", &[])?)?;
    }
    Ok(tax_total)
}
