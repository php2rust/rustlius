//! `OrderItem`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Model/OrderItem.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Model\OrderItem";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Model\OrderItemInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Component\Order\Model\OrderAwareInterface",
            r"Sylius\Component\Order\Model\RecursiveAdjustmentsAwareInterface",
            r"Sylius\Component\Order\Model\AdjustableInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $order")
        .property("protected $quantity = 0")
        .property("protected $unitPrice = 0")
        .property("protected ?int $originalUnitPrice = 0")
        .property("protected $total = 0")
        .property("protected $immutable = false")
        .property("protected $units")
        .property("protected $unitsTotal = 0")
        .property("protected $adjustments")
        .property("protected $adjustmentsTotal = 0")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getQuantity(): int", "quantity")
        .getter("getOrder(): ?OrderInterface", "order")
        .method("setOrder(?OrderInterface $order): void", set_order)
        .getter("getUnitPrice(): int", "unitPrice")
        .method("setUnitPrice(int $unitPrice): void", set_unit_price)
        .getter("getOriginalUnitPrice(): ?int", "originalUnitPrice")
        .setter(
            "setOriginalUnitPrice(?int $originalUnitPrice): void",
            "originalUnitPrice",
        )
        .getter("getTotal(): int", "total")
        .method(
            "recalculateAdjustmentsTotal(): void",
            recalculate_adjustments_total,
        )
        .method("recalculateUnitsTotal(): void", recalculate_units_total)
        .method("equals(OrderItemInterface $orderItem): bool", equals)
        .getter("isImmutable(): bool", "immutable")
        .setter("setImmutable(bool $immutable): void", "immutable")
        .getter("getUnits(): Collection", "units")
        .method("addUnit(OrderItemUnitInterface $itemUnit): void", add_unit)
        .method(
            "removeUnit(OrderItemUnitInterface $itemUnit): void",
            remove_unit,
        )
        .contains("hasUnit(OrderItemUnitInterface $itemUnit): bool", "units")
        .method(
            "getAdjustments(?string $type = null): Collection",
            get_adjustments,
        )
        .method(
            "getAdjustmentsRecursively(?string $type = null): Collection",
            get_adjustments_recursively,
        )
        .method(
            "addAdjustment(AdjustmentInterface $adjustment): void",
            add_adjustment,
        )
        .method(
            "removeAdjustment(AdjustmentInterface $adjustment): void",
            remove_adjustment,
        )
        .contains(
            "hasAdjustment(AdjustmentInterface $adjustment): bool",
            "adjustments",
        )
        .method(
            "getAdjustmentsTotal(?string $type = null): int",
            get_adjustments_total,
        )
        .method(
            "getAdjustmentsTotalRecursively(?string $type = null): int",
            get_adjustments_total_recursively,
        )
        .method(
            "removeAdjustments(?string $type = null): void",
            remove_adjustments,
        )
        .method(
            "removeAdjustmentsRecursively(?string $type = null): void",
            remove_adjustments_recursively,
        )
        .method("protected recalculateTotal(): void", recalculate_total)
        .method(
            "protected addToAdjustmentsTotal(AdjustmentInterface $adjustment): void",
            add_to_adjustments_total,
        )
        .method(
            "protected subtractFromAdjustmentsTotal(AdjustmentInterface $adjustment): void",
            subtract_from_adjustments_total,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("adjustments", collection::empty())?;
    this.set("units", collection::empty())?;
    Ok(Value::Null)
}

/// `setOrder()`.
fn set_order(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let current_order = this.call("getOrder", &[])?;
    if same(&current_order, order) {
        return Ok(Value::Null);
    }
    this.set("order", Value::Null)?;
    if !current_order.is_null() {
        current_order.call("removeItem", &[this])?;
    }
    if order.is_null() {
        return Ok(Value::Null);
    }
    this.set("order", order.clone())?;
    if !order.call("hasItem", &[this])?.is_truthy() {
        order.call("addItem", &[this])?;
    }
    Ok(Value::Null)
}

/// `setUnitPrice()`.
fn set_unit_price(this: &Value, args: &[Value]) -> Outcome {
    let unit_price = &args[0];
    this.set("unitPrice", unit_price.clone())?;
    this.call("recalculateUnitsTotal", &[])?;
    Ok(Value::Null)
}

/// `recalculateAdjustmentsTotal()`.
fn recalculate_adjustments_total(this: &Value, _: &[Value]) -> Outcome {
    this.set("adjustmentsTotal", Value::from(0))?;
    for (_, adjustment) in this.get("adjustments")?.pairs()? {
        if !adjustment.call("isNeutral", &[])?.is_truthy() {
            this.set(
                "adjustmentsTotal",
                ops::add(
                    &this.get("adjustmentsTotal")?,
                    &adjustment.call("getAmount", &[])?,
                )?,
            )?;
        }
    }
    this.call("recalculateTotal", &[])?;
    Ok(Value::Null)
}

/// `recalculateUnitsTotal()`.
fn recalculate_units_total(this: &Value, _: &[Value]) -> Outcome {
    this.set("unitsTotal", Value::from(0))?;
    for (_, unit) in this.get("units")?.pairs()? {
        this.set(
            "unitsTotal",
            ops::add(&this.get("unitsTotal")?, &unit.call("getTotal", &[])?)?,
        )?;
    }
    this.call("recalculateTotal", &[])?;
    Ok(Value::Null)
}

/// `equals()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn equals(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    Ok(Value::from(same(this, order_item)))
}

/// `addUnit()`.
fn add_unit(this: &Value, args: &[Value]) -> Outcome {
    let item_unit = &args[0];
    if !same(this, &item_unit.call("getOrderItem", &[])?) {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "This order item unit is assigned to a different order item.",
            )],
        )?);
    }
    if !this.call("hasUnit", &[item_unit])?.is_truthy() {
        this.get("units")?.call("add", &[item_unit])?;
        this.set(
            "quantity",
            ops::add(&this.get("quantity")?, &Value::from(1))?,
        )?;
        this.set(
            "unitsTotal",
            ops::add(&this.get("unitsTotal")?, &item_unit.call("getTotal", &[])?)?,
        )?;
        this.call("recalculateTotal", &[])?;
    }
    Ok(Value::Null)
}

/// `removeUnit()`.
fn remove_unit(this: &Value, args: &[Value]) -> Outcome {
    let item_unit = &args[0];
    if this.call("hasUnit", &[item_unit])?.is_truthy() {
        this.get("units")?.call("removeElement", &[item_unit])?;
        this.set(
            "quantity",
            ops::sub(&this.get("quantity")?, &Value::from(1))?,
        )?;
        this.set(
            "unitsTotal",
            ops::sub(&this.get("unitsTotal")?, &item_unit.call("getTotal", &[])?)?,
        )?;
        this.call("recalculateTotal", &[])?;
    }
    Ok(Value::Null)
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

/// `getAdjustmentsRecursively()`.
fn get_adjustments_recursively(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let adjustments = php::clone(&this.call("getAdjustments", &[type_])?)?;
    for (_, unit) in this.get("units")?.pairs()? {
        for (_, adjustment) in unit.call("getAdjustments", &[type_])?.pairs()? {
            adjustments.call("add", &[&adjustment])?;
        }
    }
    Ok(adjustments)
}

/// `addAdjustment()`.
fn add_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    if !this.call("hasAdjustment", &[adjustment])?.is_truthy() {
        this.get("adjustments")?.call("add", &[adjustment])?;
        this.call("addToAdjustmentsTotal", &[adjustment])?;
        adjustment.call("setAdjustable", &[this])?;
        this.call("recalculateAdjustmentsTotal", &[])?;
    }
    Ok(Value::Null)
}

/// `removeAdjustment()`.
fn remove_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    if !adjustment.call("isLocked", &[])?.is_truthy()
        && this.call("hasAdjustment", &[adjustment])?.is_truthy()
    {
        this.get("adjustments")?
            .call("removeElement", &[adjustment])?;
        this.call("subtractFromAdjustmentsTotal", &[adjustment])?;
        adjustment.call("setAdjustable", &[&Value::Null])?;
        this.call("recalculateAdjustmentsTotal", &[])?;
    }
    Ok(Value::Null)
}

/// `getAdjustmentsTotal()`.
fn get_adjustments_total(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    if type_.is_null() {
        return this.get("adjustmentsTotal");
    }
    let mut total = Value::from(0);
    for (_, adjustment) in this.call("getAdjustments", &[type_])?.pairs()? {
        if !adjustment.call("isNeutral", &[])?.is_truthy() {
            total = ops::add(&total, &adjustment.call("getAmount", &[])?)?;
        }
    }
    Ok(total)
}

/// `getAdjustmentsTotalRecursively()`.
fn get_adjustments_total_recursively(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let mut total = Value::from(0);
    for (_, adjustment) in this.call("getAdjustmentsRecursively", &[type_])?.pairs()? {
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
    this.call("recalculateAdjustmentsTotal", &[])?;
    Ok(Value::Null)
}

/// `removeAdjustmentsRecursively()`.
fn remove_adjustments_recursively(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    this.call("removeAdjustments", &[type_])?;
    for (_, unit) in this.get("units")?.pairs()? {
        unit.call("removeAdjustments", &[type_])?;
    }
    Ok(Value::Null)
}

/// `recalculateTotal()`.
fn recalculate_total(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "total",
        ops::add(&this.get("unitsTotal")?, &this.get("adjustmentsTotal")?)?,
    )?;
    if ops::less(&this.get("total")?, &Value::from(0)) {
        this.set("total", Value::from(0))?;
    }
    if !this.get("order")?.is_null() {
        this.get("order")?.call("recalculateItemsTotal", &[])?;
    }
    Ok(Value::Null)
}

/// `addToAdjustmentsTotal()`.
fn add_to_adjustments_total(this: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    if !adjustment.call("isNeutral", &[])?.is_truthy() {
        this.set(
            "adjustmentsTotal",
            ops::add(
                &this.get("adjustmentsTotal")?,
                &adjustment.call("getAmount", &[])?,
            )?,
        )?;
        this.call("recalculateTotal", &[])?;
    }
    Ok(Value::Null)
}

/// `subtractFromAdjustmentsTotal()`.
fn subtract_from_adjustments_total(this: &Value, args: &[Value]) -> Outcome {
    let adjustment = &args[0];
    if !adjustment.call("isNeutral", &[])?.is_truthy() {
        this.set(
            "adjustmentsTotal",
            ops::sub(
                &this.get("adjustmentsTotal")?,
                &adjustment.call("getAmount", &[])?,
            )?,
        )?;
        this.call("recalculateTotal", &[])?;
    }
    Ok(Value::Null)
}
