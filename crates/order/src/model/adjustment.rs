//! `Adjustment`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Model/Adjustment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Model\Adjustment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Model\AdjustmentInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .property("protected $id")
        .property("protected $order")
        .property("protected $orderItem")
        .property("protected $orderItemUnit")
        .property("protected $type")
        .property("protected $label")
        .property("protected $amount = 0")
        .property("protected $neutral = false")
        .property("protected $locked = false")
        .property("protected $originCode")
        .property("protected $details = []")
        .method("__construct()", constructor)
        .method("__clone()", clone)
        .getter("getId()", "id")
        .method("getAdjustable(): ?AdjustableInterface", get_adjustable)
        .method(
            "setAdjustable(?AdjustableInterface $adjustable): void",
            set_adjustable,
        )
        .getter("getType(): ?string", "type")
        .setter("setType(?string $type): void", "type")
        .getter("getLabel(): ?string", "label")
        .setter("setLabel(?string $label): void", "label")
        .getter("getAmount(): int", "amount")
        .method("setAmount(int $amount): void", set_amount)
        .getter("isNeutral(): bool", "neutral")
        .method("setNeutral(bool $neutral): void", set_neutral)
        .getter("isLocked(): bool", "locked")
        .method("lock(): void", lock)
        .method("unlock(): void", unlock)
        .method("isCharge(): bool", is_charge)
        .method("isCredit(): bool", is_credit)
        .getter("getOriginCode(): ?string", "originCode")
        .setter("setOriginCode(?string $originCode): void", "originCode")
        .getter("getOrder(): ?OrderInterface", "order")
        .getter("getOrderItem(): ?OrderItemInterface", "orderItem")
        .getter(
            "getOrderItemUnit(): ?OrderItemUnitInterface",
            "orderItemUnit",
        )
        .getter("getDetails(): array", "details")
        .setter("setDetails(array $details): void", "details")
        .method(
            "private recalculateAdjustable(): void",
            recalculate_adjustable,
        )
        .method(
            "private assignAdjustable(AdjustableInterface $adjustable): void",
            assign_adjustable,
        )
        .method("private assertNotLocked(): void", assert_not_locked)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__clone()`.
fn clone(this: &Value, _: &[Value]) -> Outcome {
    this.set("id", Value::Null)?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("updatedAt", Value::Null)?;
    Ok(Value::Null)
}

/// `getAdjustable()`.
fn get_adjustable(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("order")? {
        Value::Null => match this.get("orderItem")? {
            Value::Null => this.get("orderItemUnit")?,
            value => value,
        },
        value => value,
    })
}

/// `setAdjustable()`.
fn set_adjustable(this: &Value, args: &[Value]) -> Outcome {
    let adjustable = &args[0];
    this.call("assertNotLocked", &[])?;
    let current_adjustable = this.call("getAdjustable", &[])?;
    if same(&current_adjustable, adjustable) {
        return Ok(Value::Null);
    }
    this.set("orderItemUnit", Value::Null)?;
    this.set("orderItem", this.get("orderItemUnit")?)?;
    this.set("order", this.get("orderItem")?)?;
    if !current_adjustable.is_null() {
        current_adjustable.call("removeAdjustment", &[this])?;
    }
    if adjustable.is_null() {
        return Ok(Value::Null);
    }
    this.call("assignAdjustable", &[adjustable])?;
    adjustable.call("addAdjustment", &[this])?;
    Ok(Value::Null)
}

/// `setAmount()`.
fn set_amount(this: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    this.set("amount", amount.clone())?;
    if !this.call("isNeutral", &[])?.is_truthy() {
        this.call("recalculateAdjustable", &[])?;
    }
    Ok(Value::Null)
}

/// `setNeutral()`.
fn set_neutral(this: &Value, args: &[Value]) -> Outcome {
    let neutral = &args[0];
    if !same(&this.get("neutral")?, neutral) {
        this.set("neutral", neutral.clone())?;
        this.call("recalculateAdjustable", &[])?;
    }
    Ok(Value::Null)
}

/// `lock()`.
fn lock(this: &Value, _: &[Value]) -> Outcome {
    this.set("locked", Value::from(true))?;
    Ok(Value::Null)
}

/// `unlock()`.
fn unlock(this: &Value, _: &[Value]) -> Outcome {
    this.set("locked", Value::from(false))?;
    Ok(Value::Null)
}

/// `isCharge()`.
fn is_charge(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &this.get("amount")?,
        &Value::from(0),
    )))
}

/// `isCredit()`.
fn is_credit(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &Value::from(0),
        &this.get("amount")?,
    )))
}

/// `recalculateAdjustable()`.
fn recalculate_adjustable(this: &Value, _: &[Value]) -> Outcome {
    let adjustable = this.call("getAdjustable", &[])?;
    if !adjustable.is_null() {
        adjustable.call("recalculateAdjustmentsTotal", &[])?;
    }
    Ok(Value::Null)
}

/// `assignAdjustable()`.
fn assign_adjustable(this: &Value, args: &[Value]) -> Outcome {
    let adjustable = &args[0];
    if adjustable.is_a(r"Sylius\Component\Order\Model\OrderInterface") {
        this.set("order", adjustable.clone())?;
        return Ok(Value::Null);
    }
    if adjustable.is_a(r"Sylius\Component\Order\Model\OrderItemInterface") {
        this.set("orderItem", adjustable.clone())?;
        return Ok(Value::Null);
    }
    if adjustable.is_a(r"Sylius\Component\Order\Model\OrderItemUnitInterface") {
        this.set("orderItemUnit", adjustable.clone())?;
        return Ok(Value::Null);
    }
    Err(php::exception(
        "InvalidArgumentException",
        &[&Value::from(
            "Given adjustable object class is not supported.",
        )],
    )?)
}

/// `assertNotLocked()`.
fn assert_not_locked(this: &Value, _: &[Value]) -> Outcome {
    if this.call("isLocked", &[])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from("Adjustment is locked and cannot be modified.")],
        )?);
    }
    Ok(Value::Null)
}
