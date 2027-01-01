//! `CartItemAdder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Adder/CartItemAdder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Adder\CartItemAdder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\OrderBundle\Adder\CartItemAdderInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
        ])
        .property("private EventDispatcherInterface $eventDispatcher")
        .property("private ObjectManager $orderManager")
        .method(
            "__construct(EventDispatcherInterface $eventDispatcher, ObjectManager $orderManager)",
            constructor,
        )
        .method(
            "add(AddToCartCommandInterface $addToCartCommand): void",
            add,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("eventDispatcher", args[0].clone())?;
    this.set("orderManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `add()`.
fn add(this: &Value, args: &[Value]) -> Outcome {
    let add_to_cart_command = &args[0];
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[add_to_cart_command],
            )?,
            &Value::from("sylius.cart_item_add"),
        ],
    )?;
    this.get("orderManager")?
        .call("persist", &[&add_to_cart_command.call("getCart", &[])?])?;
    this.get("orderManager")?.call("flush", &[])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[add_to_cart_command],
            )?,
            &Value::from("sylius.cart_item_post_add"),
        ],
    )?;
    Ok(Value::Null)
}
