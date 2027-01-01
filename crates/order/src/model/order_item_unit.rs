//! `OrderItemUnit`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Model/OrderItemUnit.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Model\OrderItemUnit";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Model\OrderItemUnitInterface",
            r"Sylius\Component\Order\Model\AdjustableInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $adjustments")
        .property("protected $adjustmentsTotal = 0")
        .property("protected OrderItemInterface $orderItem")
        .method("__construct(OrderItemInterface $orderItem)", constructor)
        .getter("getId()", "id")
        .method("getTotal(): int", get_total)
        .getter("getOrderItem(): OrderItemInterface", "orderItem")
        .method(
            "getAdjustments(?string $type = null): Collection",
            get_adjustments,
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
            "removeAdjustments(?string $type = null): void",
            remove_adjustments,
        )
        .method(
            "recalculateAdjustmentsTotal(): void",
            recalculate_adjustments_total,
        )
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
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItem", args[0].clone())?;
    this.set("adjustments", collection::empty())?;
    this.get("orderItem")?.call("addUnit", &[this])?;
    Ok(Value::Null)
}

/// `getTotal()`.
fn get_total(this: &Value, _: &[Value]) -> Outcome {
    let total = ops::add(
        &this.get("orderItem")?.call("getUnitPrice", &[])?,
        &this.get("adjustmentsTotal")?,
    )?;
    if ops::less(&total, &Value::from(0)) {
        return Ok(Value::from(0));
    }
    Ok(total)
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
    this.call("addToAdjustmentsTotal", &[adjustment])?;
    this.get("orderItem")?.call("recalculateUnitsTotal", &[])?;
    adjustment.call("setAdjustable", &[this])?;
    this.call("recalculateAdjustmentsTotal", &[])?;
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
    this.call("subtractFromAdjustmentsTotal", &[adjustment])?;
    this.get("orderItem")?.call("recalculateUnitsTotal", &[])?;
    adjustment.call("setAdjustable", &[&Value::Null])?;
    this.call("recalculateAdjustmentsTotal", &[])?;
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

/// `removeAdjustments()`.
fn remove_adjustments(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    for (_, adjustment) in this.call("getAdjustments", &[type_])?.pairs()? {
        this.call("removeAdjustment", &[&adjustment])?;
    }
    this.call("recalculateAdjustmentsTotal", &[])?;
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
    }
    Ok(Value::Null)
}
