//! `CartItemAddListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/CartItemAddListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\CartItemAddListener";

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
        .method("addToOrder(GenericEvent $event): void", add_to_order)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderModifier", args[0].clone())?;
    Ok(Value::Null)
}

/// `addToOrder()`.
fn add_to_order(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let add_to_cart_command = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &add_to_cart_command,
        &Value::from(r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface"),
    ])?;
    this.get("orderModifier")?.call(
        "addToOrder",
        &[
            &add_to_cart_command.call("getCart", &[])?,
            &add_to_cart_command.call("getCartItem", &[])?,
        ],
    )?;
    Ok(Value::Null)
}
