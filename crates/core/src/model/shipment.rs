//! `Shipment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Shipment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Shipment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Shipping\Model\Shipment")
        .implements(&[
            r"Sylius\Component\Core\Model\ShipmentInterface",
            r"Sylius\Component\Order\Model\AdjustableInterface",
            r"Sylius\Component\Order\Model\OrderAwareInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $order")
        .property("protected $adjustments")
        .property("protected $adjustmentsTotal = 0")
        .method("__construct()", constructor)
        .method(
            r"getOrder(): ?\Sylius\Component\Order\Model\OrderInterface",
            get_order,
        )
        .setter(
            r"setOrder(?\Sylius\Component\Order\Model\OrderInterface $order): void",
            "order",
        )
        .method(
            "getAdjustments(?string $type = null): Collection",
            get_adjustments,
        )
        .method(
            r"addAdjustment(\Sylius\Component\Order\Model\AdjustmentInterface $adjustment): void",
            add_adjustment,
        )
        .method(
            "removeAdjustment(\
                 \\Sylius\\Component\\Order\\Model\\AdjustmentInterface $adjustment): void",
            remove_adjustment,
        )
        .contains(
            r"hasAdjustment(\Sylius\Component\Order\Model\AdjustmentInterface $adjustment): bool",
            "adjustments",
        )
        .method(
            "getAdjustmentsTotal(?string $type = null): int",
            get_adjustments_total,
        )
        .method(
            "removeAdjustments(?string $type = null): void",
            remove_adjustments,
        )
        .method(
            "recalculateAdjustmentsTotal(): void",
            recalculate_adjustments_total,
        )
        .method("getShippingUnitTotal(): int", get_shipping_unit_total)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Shipping\Model\Shipment",
        "__construct",
        &[],
    )?;
    this.set("adjustments", collection::empty())?;
    Ok(Value::Null)
}

/// `getOrder()`.
fn get_order(this: &Value, _: &[Value]) -> Outcome {
    assert::null_or_is_instance_of(&[
        &this.get("order")?,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    this.get("order")
}

/// `getAdjustments()`.
fn get_adjustments(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    if type_.is_null() {
        return this.get("adjustments");
    }
    this.get("adjustments")?.call(
        "filter",
        &[&{
            let type_ = type_.clone();
            php::closure(move |args| {
                let adjustment = &args[0];
                Ok(Value::from(same(&type_, &adjustment.call("getType", &[])?)))
            })
        }],
    )
}

/// `addAdjustment()`.
fn add_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    if this.call("hasAdjustment", &[adjustment])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.get("adjustments")?.call("add", &[adjustment])?;
    adjustment.call("setShipment", &[this])?;
    this.call("recalculateAdjustmentsTotal", &[])?;
    this.get("order")?
        .call("recalculateAdjustmentsTotal", &[])?;
    Ok(Value::Null)
}

/// `removeAdjustment()`.
fn remove_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    if adjustment.call("isLocked", &[])?.is_truthy()
        || !this.call("hasAdjustment", &[adjustment])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    this.get("adjustments")?
        .call("removeElement", &[adjustment])?;
    adjustment.call("setShipment", &[&Value::Null])?;
    this.call("recalculateAdjustmentsTotal", &[])?;
    this.get("order")?
        .call("recalculateAdjustmentsTotal", &[])?;
    Ok(Value::Null)
}

/// `getAdjustmentsTotal()`.
fn get_adjustments_total(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let mut total = Value::from(0);
    for (_, adjustment) in this.call("getAdjustments", &[type_])?.pairs()? {
        if !adjustment.call("isNeutral", &[])?.is_truthy() {
            total = ops::add(&total, &adjustment.call("getAmount", &[])?)?;
        }
    }
    Ok(total)
}

/// `removeAdjustments()`.
fn remove_adjustments(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    for (_, adjustment) in this.call("getAdjustments", &[type_])?.pairs()? {
        this.call("removeAdjustment", &[&adjustment])?;
    }
    Ok(Value::Null)
}

/// `recalculateAdjustmentsTotal()`.
fn recalculate_adjustments_total(this: &Value, _: &[Value]) -> Outcome {
    this.set("adjustmentsTotal", this.call("getAdjustmentsTotal", &[])?)?;
    Ok(Value::Null)
}

/// `getShippingUnitTotal()`.
fn get_shipping_unit_total(this: &Value, _: &[Value]) -> Outcome {
    php::array_sum(&[&php::array_map(&[
        &php::closure(move |args| {
            let shipment_unit = &args[0];
            assert::is_instance_of(&[
                shipment_unit,
                &Value::from(r"Sylius\Component\Core\Model\OrderItemUnitInterface"),
            ])?;
            shipment_unit.call("getTotal", &[])
        }),
        &this.get("units")?.call("toArray", &[])?,
    ])?])
}
