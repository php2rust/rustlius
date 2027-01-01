//! `AddToCartCommandFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Factory/AddToCartCommandFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Factory\AddToCartCommandFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\OrderBundle\Factory\AddToCartCommandFactoryInterface"])
        .import(&[
            r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommandInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Order\Model\OrderItemInterface",
        ])
        .method(
            "createWithCartAndCartItem(\
                 OrderInterface $cart, OrderItemInterface $cartItem): \
                 AddToCartCommandInterface",
            create_with_cart_and_cart_item,
        )
        .register();
}

/// `createWithCartAndCartItem()`.
fn create_with_cart_and_cart_item(_: &Value, args: &[Value]) -> Outcome {
    let cart = &args[0];
    let cart_item = &args[1];
    construct(
        r"Sylius\Bundle\OrderBundle\Controller\AddToCartCommand",
        &[cart, cart_item],
    )
}
