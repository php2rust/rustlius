//! `ChangeItemQuantityInCartHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart/ChangeItemQuantityInCartHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Cart\ChangeItemQuantityInCartHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Cart\ChangeItemQuantityInCart",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface",
            r"Sylius\Component\Order\Processor\OrderProcessorInterface",
            r"Sylius\Component\Order\Repository\OrderItemRepositoryInterface",
        ])
        .property("private OrderItemRepositoryInterface $orderItemRepository")
        .property("private OrderItemQuantityModifierInterface $orderItemQuantityModifier")
        .property("private OrderProcessorInterface $orderProcessor")
        .method(
            "__construct(\
                 OrderItemRepositoryInterface $orderItemRepository, \
                 OrderItemQuantityModifierInterface $orderItemQuantityModifier, \
                 OrderProcessorInterface $orderProcessor)",
            constructor,
        )
        .method(
            "__invoke(ChangeItemQuantityInCart $command): OrderInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemRepository", args[0].clone())?;
    this.set("orderItemQuantityModifier", args[1].clone())?;
    this.set("orderProcessor", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let order_item = this.get("orderItemRepository")?.call(
        "findOneByIdAndCartTokenValue",
        &[
            &command.get("orderItemId")?,
            &command.get("orderTokenValue")?,
        ],
    )?;
    assert::not_null(&[&order_item])?;
    let cart = order_item.call("getOrder", &[])?;
    assert::same(&[
        &cart.call("getTokenValue", &[])?,
        &command.get("orderTokenValue")?,
    ])?;
    this.get("orderItemQuantityModifier")?
        .call("modify", &[&order_item, &command.get("quantity")?])?;
    this.get("orderProcessor")?.call("process", &[&cart])?;
    Ok(cart)
}
