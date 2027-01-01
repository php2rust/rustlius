//! `LimitingOrderItemQuantityModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart/Modifier/LimitingOrderItemQuantityModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Cart\Modifier\LimitingOrderItemQuantityModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderItemInterface",
            r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface",
        ])
        .property("private OrderItemQuantityModifierInterface $decoratedOrderItemQuantityModifier")
        .property("private int $limit")
        .method(
            "__construct(\
                 OrderItemQuantityModifierInterface $decoratedOrderItemQuantityModifier, int \
                 $limit)",
            constructor,
        )
        .method(
            "modify(OrderItemInterface $orderItem, int $targetQuantity): void",
            modify,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedOrderItemQuantityModifier", args[0].clone())?;
    this.set("limit", args[1].clone())?;
    Ok(Value::Null)
}

/// `modify()`.
fn modify(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    let mut target_quantity = args[1].clone();
    target_quantity = php::min(&[&target_quantity, &this.get("limit")?])?;
    this.get("decoratedOrderItemQuantityModifier")?
        .call("modify", &[order_item, &target_quantity])?;
    Ok(Value::Null)
}
