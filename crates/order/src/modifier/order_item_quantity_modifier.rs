//! `OrderItemQuantityModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Modifier/OrderItemQuantityModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Modifier\OrderItemQuantityModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface"])
        .import(&[
            r"Sylius\Component\Order\Factory\OrderItemUnitFactoryInterface",
            r"Sylius\Component\Order\Model\OrderItemInterface",
        ])
        .property("private OrderItemUnitFactoryInterface $orderItemUnitFactory")
        .method(
            "__construct(OrderItemUnitFactoryInterface $orderItemUnitFactory)",
            constructor,
        )
        .method(
            "modify(OrderItemInterface $orderItem, int $targetQuantity): void",
            modify,
        )
        .method(
            "private increaseUnitsNumber(OrderItemInterface $orderItem, int $increaseBy): void",
            increase_units_number,
        )
        .method(
            "private decreaseUnitsNumber(OrderItemInterface $orderItem, int $decreaseBy): void",
            decrease_units_number,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemUnitFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `modify()`.
fn modify(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let target_quantity = &args[1];
    let current_quantity = order_item.call("getQuantity", &[])?;
    if !ops::less(&Value::from(0), target_quantity) || same(&current_quantity, target_quantity) {
        return Ok(Value::Null);
    }
    if ops::less(target_quantity, &current_quantity) {
        this.call(
            "decreaseUnitsNumber",
            &[order_item, &ops::sub(&current_quantity, target_quantity)?],
        )?;
    } else if ops::less(&current_quantity, target_quantity) {
        this.call(
            "increaseUnitsNumber",
            &[order_item, &ops::sub(target_quantity, &current_quantity)?],
        )?;
    }
    Ok(Value::Null)
}

/// `increaseUnitsNumber()`.
fn increase_units_number(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let increase_by = &args[1];
    {
        let mut i = Value::from(0);
        while ops::less(&i, increase_by) {
            this.get("orderItemUnitFactory")?
                .call("createForItem", &[order_item])?;
            i = ops::add(&i, &Value::from(1))?;
        }
    }
    Ok(Value::Null)
}

/// `decreaseUnitsNumber()`.
fn decrease_units_number(_: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let mut decrease_by = args[1].clone();
    for (_, unit) in order_item.call("getUnits", &[])?.pairs()? {
        if !ops::less(&Value::from(0), &{
            let old = decrease_by.clone();
            decrease_by = ops::sub(&decrease_by, &Value::from(1))?;
            old
        }) {
            break;
        }
        order_item.call("removeUnit", &[&unit])?;
    }
    Ok(Value::Null)
}
