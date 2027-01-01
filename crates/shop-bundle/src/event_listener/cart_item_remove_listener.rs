//! `CartItemRemoveListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/CartItemRemoveListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\CartItemRemoveListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Order\Modifier\OrderModifierInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private OrderModifierInterface $orderModifier")
        .method(
            "__construct(OrderModifierInterface $orderModifier)",
            constructor,
        )
        .method(
            "removeFromOrder(GenericEvent $event): void",
            remove_from_order,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderModifier", args[0].clone())?;
    Ok(Value::Null)
}

/// `removeFromOrder()`.
fn remove_from_order(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let order_item = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &order_item,
        &Value::from(r"Sylius\Component\Core\Model\OrderItemInterface"),
    ])?;
    this.get("orderModifier")?.call(
        "removeFromOrder",
        &[&order_item.call("getOrder", &[])?, &order_item],
    )?;
    Ok(Value::Null)
}
