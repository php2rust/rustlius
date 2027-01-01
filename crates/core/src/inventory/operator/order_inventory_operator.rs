//! `OrderInventoryOperator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory/Operator/OrderInventoryOperator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Inventory\Operator\OrderInventoryOperator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Inventory\Operator\OrderInventoryOperatorInterface"])
        .import(&[r"Sylius\Component\Core\Model\OrderInterface"])
        .method("cancel(OrderInterface $order): void", cancel)
        .method("hold(OrderInterface $order): void", hold)
        .method("sell(OrderInterface $order): void", sell)
        .method("private release(OrderInterface $order): void", release)
        .method("private giveBack(OrderInterface $order): void", give_back)
        .register();
}

/// `cancel()`.
fn cancel(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if php::in_array(&[
        &order.call("getPaymentState", &[])?,
        &Value::from(php_array!["paid", "refunded"]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.call("giveBack", &[order])?;
        return Ok(Value::Null);
    }
    this.call("release", &[order])?;
    Ok(Value::Null)
}

/// `hold()`.
fn hold(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, order_item) in order.call("getItems", &[])?.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if !variant.call("isTracked", &[])?.is_truthy() {
            continue;
        }
        variant.call(
            "setOnHold",
            &[&ops::add(
                &variant.call("getOnHold", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `sell()`.
fn sell(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, order_item) in order.call("getItems", &[])?.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if !variant.call("isTracked", &[])?.is_truthy() {
            continue;
        }
        if ops::less(
            &ops::sub(
                &variant.call("getOnHold", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?,
            &Value::from(0),
        ) {
            return Err(php::exception(
                r"Sylius\Component\Core\Inventory\Exception\NotEnoughUnitsOnHoldException",
                &[&variant.call("getName", &[])?],
            )?);
        }
        if ops::less(
            &ops::sub(
                &variant.call("getOnHand", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?,
            &Value::from(0),
        ) {
            return Err(php::exception(
                r"Sylius\Component\Core\Inventory\Exception\NotEnoughUnitsOnHandException",
                &[&variant.call("getName", &[])?],
            )?);
        }
        variant.call(
            "setOnHold",
            &[&ops::sub(
                &variant.call("getOnHold", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?],
        )?;
        variant.call(
            "setOnHand",
            &[&ops::sub(
                &variant.call("getOnHand", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `release()`.
fn release(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, order_item) in order.call("getItems", &[])?.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if !variant.call("isTracked", &[])?.is_truthy() {
            continue;
        }
        if ops::less(
            &ops::sub(
                &variant.call("getOnHold", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?,
            &Value::from(0),
        ) {
            return Err(php::exception(
                r"Sylius\Component\Core\Inventory\Exception\NotEnoughUnitsOnHoldException",
                &[&variant.call("getName", &[])?],
            )?);
        }
        variant.call(
            "setOnHold",
            &[&ops::sub(
                &variant.call("getOnHold", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `giveBack()`.
fn give_back(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, order_item) in order.call("getItems", &[])?.pairs()? {
        let variant = order_item.call("getVariant", &[])?;
        if !variant.call("isTracked", &[])?.is_truthy() {
            continue;
        }
        variant.call(
            "setOnHand",
            &[&ops::add(
                &variant.call("getOnHand", &[])?,
                &order_item.call("getQuantity", &[])?,
            )?],
        )?;
    }
    Ok(Value::Null)
}
