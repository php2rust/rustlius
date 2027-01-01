//! `OrderModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Modifier/OrderModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Modifier\OrderModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Modifier\OrderModifierInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Order\Model\OrderItemInterface",
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
        ])
        .property("private OrderProcessorInterface $orderProcessor")
        .property("private OrderItemQuantityModifierInterface $orderItemQuantityModifier")
        .method(
            "__construct(\
                 OrderProcessorInterface $orderProcessor, OrderItemQuantityModifierInterface \
                 $orderItemQuantityModifier)",
            constructor,
        )
        .method(
            "addToOrder(OrderInterface $cart, OrderItemInterface $cartItem): void",
            add_to_order,
        )
        .method(
            "removeFromOrder(OrderInterface $cart, OrderItemInterface $item): void",
            remove_from_order,
        )
        .method(
            "private resolveOrderItem(OrderInterface $cart, OrderItemInterface $item): void",
            resolve_order_item,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderProcessor", args[0].clone())?;
    this.set("orderItemQuantityModifier", args[1].clone())?;
    Ok(Value::Null)
}

/// `addToOrder()`.
fn add_to_order(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let cart_item = &args[1];
    this.call("resolveOrderItem", &[cart, cart_item])?;
    this.get("orderProcessor")?.call("process", &[cart])?;
    Ok(Value::Null)
}

/// `removeFromOrder()`.
fn remove_from_order(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let item = &args[1];
    cart.call("removeItem", &[item])?;
    this.get("orderProcessor")?.call("process", &[cart])?;
    Ok(Value::Null)
}

/// `resolveOrderItem()`.
fn resolve_order_item(this: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let item = &args[1];
    for (_, existing_item) in cart.call("getItems", &[])?.pairs()? {
        if item.call("equals", &[&existing_item])?.is_truthy() {
            this.get("orderItemQuantityModifier")?.call(
                "modify",
                &[
                    &existing_item,
                    &ops::add(
                        &existing_item.call("getQuantity", &[])?,
                        &item.call("getQuantity", &[])?,
                    )?,
                ],
            )?;
            return Ok(Value::Null);
        }
    }
    cart.call("addItem", &[item])?;
    Ok(Value::Null)
}
