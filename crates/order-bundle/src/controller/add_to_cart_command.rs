//! `AddToCartCommand` and its interface.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Controller/AddToCartCommand.php src/Sylius/Bundle/OrderBundle/Controller/AddToCartCommandInterface.php

use php_class::interface;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommand";

/// The interface.
pub const INTERFACE: &str = r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface";

const METHODS: [&str; 2] = [
    "getCart(): OrderInterface",
    "getCartItem(): OrderItemInterface",
];

/// Registers the class.
pub fn declare() {
    interface(INTERFACE, &METHODS);
    Class::new(CLASS)
        .implements(&[INTERFACE])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Order\Model\OrderItemInterface",
        ])
        .property("private OrderInterface $cart")
        .property("private OrderItemInterface $cartItem")
        .method(
            "__construct(OrderInterface $cart, OrderItemInterface $cartItem)",
            |this, args| {
                this.set("cart", args[0].clone())?;
                this.set("cartItem", args[1].clone())?;
                Ok(Value::Null)
            },
        )
        .getter(METHODS[0], "cart")
        .getter(METHODS[1], "cartItem")
        .register();
}
