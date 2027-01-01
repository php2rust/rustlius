//! `RemoveItemFromCartHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart/RemoveItemFromCartHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Cart\RemoveItemFromCartHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Cart\RemoveItemFromCart",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Order\Modifier\OrderModifierInterface",
            r"Sylius\Component\Order\Repository\OrderItemRepositoryInterface",
        ])
        .property("private OrderItemRepositoryInterface $orderItemRepository")
        .property("private OrderModifierInterface $orderModifier")
        .method(
            "__construct(\
                 OrderItemRepositoryInterface $orderItemRepository, OrderModifierInterface \
                 $orderModifier)",
            constructor,
        )
        .method(
            "__invoke(RemoveItemFromCart $removeItemFromCart): OrderInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemRepository", args[0].clone())?;
    this.set("orderModifier", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let remove_item_from_cart = &args[0];
    let order_item = this.get("orderItemRepository")?.call(
        "findOneByIdAndCartTokenValue",
        &[
            &remove_item_from_cart.get("itemId")?,
            &remove_item_from_cart.get("orderTokenValue")?,
        ],
    )?;
    assert::not_null(&[&order_item])?;
    let cart = order_item.call("getOrder", &[])?;
    assert::same(&[
        &cart.call("getTokenValue", &[])?,
        &remove_item_from_cart.get("orderTokenValue")?,
    ])?;
    this.get("orderModifier")?
        .call("removeFromOrder", &[&cart, &order_item])?;
    Ok(cart)
}
