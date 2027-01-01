//! `Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Model/Order.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Model\Order";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Component\Order\Model\RecursiveAdjustmentsAwareInterface",
            r"Sylius\Component\Order\Model\AdjustableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[
            "DateTimeInterface",
            r"Doctrine\Common\Collections\Collection",
        ])
        .property("protected $id")
        .property("protected $checkoutCompletedAt")
        .property("protected $number")
        .property("protected $notes")
        .property("protected $items")
        .property("protected $itemsTotal = 0")
        .property("protected $adjustments")
        .property("protected $adjustmentsTotal = 0")
        .property("protected $total = 0")
        .property("protected $state = 'cart'")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter(
            "getCheckoutCompletedAt(): ?DateTimeInterface",
            "checkoutCompletedAt",
        )
        .setter(
            "setCheckoutCompletedAt(?DateTimeInterface $checkoutCompletedAt): void",
            "checkoutCompletedAt",
        )
        .method("isCheckoutCompleted(): bool", is_checkout_completed)
        .method("completeCheckout(): void", complete_checkout)
        .getter("getNumber(): ?string", "number")
        .setter("setNumber(?string $number): void", "number")
        .getter("getNotes(): ?string", "notes")
        .setter("setNotes(?string $notes): void", "notes")
        .getter("getItems(): Collection", "items")
        .method("clearItems(): void", clear_items)
        .method("countItems(): int", count_items)
        .method("addItem(OrderItemInterface $item): void", add_item)
        .method("removeItem(OrderItemInterface $item): void", remove_item)
        .contains("hasItem(OrderItemInterface $item): bool", "items")
        .getter("getItemsTotal(): int", "itemsTotal")
        .method("recalculateItemsTotal(): void", recalculate_items_total)
        .getter("getTotal(): int", "total")
        .method("getTotalQuantity(): int", get_total_quantity)
        .getter("getState(): string", "state")
        .setter("setState(string $state): void", "state")
        .method("isEmpty(): bool", is_empty)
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
        .method(
            "recalculateAdjustmentsTotal(): void",
            recalculate_adjustments_total,
        )
        .method("canBeProcessed(): bool", can_be_processed)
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
    this.set("items", collection::empty())?;
    this.set("adjustments", collection::empty())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `isCheckoutCompleted()`.
fn is_checkout_completed(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("checkoutCompletedAt")?.is_null()))
}

/// `completeCheckout()`.
fn complete_checkout(this: &Value, _: &[Value]) -> Outcome {
    this.set("checkoutCompletedAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `clearItems()`.
fn clear_items(this: &Value, _: &[Value]) -> Outcome {
    this.get("items")?.call("clear", &[])?;
    this.call("recalculateItemsTotal", &[])?;
    Ok(Value::Null)
}

/// `countItems()`.
fn count_items(this: &Value, _: &[Value]) -> Outcome {
    this.get("items")?.call("count", &[])
}

/// `addItem()`.
fn add_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    if this.call("hasItem", &[item])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.set(
        "itemsTotal",
        ops::add(&this.get("itemsTotal")?, &item.call("getTotal", &[])?)?,
    )?;
    this.get("items")?.call("add", &[item])?;
    item.call("setOrder", &[this])?;
    this.call("recalculateTotal", &[])?;
    Ok(Value::Null)
}

/// `removeItem()`.
fn remove_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    if this.call("hasItem", &[item])?.is_truthy() {
        this.get("items")?.call("removeElement", &[item])?;
        this.set(
            "itemsTotal",
            ops::sub(&this.get("itemsTotal")?, &item.call("getTotal", &[])?)?,
        )?;
        this.call("recalculateTotal", &[])?;
        item.call("setOrder", &[&Value::Null])?;
    }
    Ok(Value::Null)
}

/// `recalculateItemsTotal()`.
fn recalculate_items_total(this: &Value, _: &[Value]) -> Outcome {
    this.set("itemsTotal", Value::from(0))?;
    for (_, item) in this.get("items")?.pairs()? {
        this.set(
            "itemsTotal",
            ops::add(&this.get("itemsTotal")?, &item.call("getTotal", &[])?)?,
        )?;
    }
    this.call("recalculateTotal", &[])?;
    Ok(Value::Null)
}

/// `getTotalQuantity()`.
fn get_total_quantity(this: &Value, _: &[Value]) -> Outcome {
    let mut quantity = Value::from(0);
    for (_, item) in this.get("items")?.pairs()? {
        quantity = ops::add(&quantity, &item.call("getQuantity", &[])?)?;
    }
    Ok(quantity)
}

/// `isEmpty()`.
fn is_empty(this: &Value, _: &[Value]) -> Outcome {
    this.get("items")?.call("isEmpty", &[])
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
    for (_, item) in this.get("items")?.pairs()? {
        for (_, adjustment) in item.call("getAdjustmentsRecursively", &[type_])?.pairs()? {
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
        if adjustment.call("isLocked", &[])?.is_truthy() {
            continue;
        }
        this.call("removeAdjustment", &[&adjustment])?;
    }
    this.call("recalculateAdjustmentsTotal", &[])?;
    Ok(Value::Null)
}

/// `removeAdjustmentsRecursively()`.
fn remove_adjustments_recursively(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    this.call("removeAdjustments", &[type_])?;
    for (_, item) in this.get("items")?.pairs()? {
        item.call("removeAdjustmentsRecursively", &[type_])?;
    }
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

/// `canBeProcessed()`.
fn can_be_processed(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(&this.get("state")?, &Value::from("cart"))))
}

/// `recalculateTotal()`.
fn recalculate_total(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "total",
        ops::add(&this.get("itemsTotal")?, &this.get("adjustmentsTotal")?)?,
    )?;
    if ops::less(&this.get("total")?, &Value::from(0)) {
        this.set("total", Value::from(0))?;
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
