//! `OrderItemUnitFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Factory/OrderItemUnitFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Factory\OrderItemUnitFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Factory\OrderItemUnitFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Order\Model\OrderItemInterface",
            r"Sylius\Component\Order\Model\OrderItemUnitInterface",
        ])
        .property("private string $className")
        .method("__construct(string $className)", constructor)
        .method("createNew(): OrderItemUnitInterface", create_new)
        .method(
            "createForItem(OrderItemInterface $orderItem): OrderItemUnitInterface",
            create_for_item,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("className", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        r"Sylius\Resource\Exception\UnsupportedMethodException",
        &[&Value::from("createNew")],
    )?)
}

/// `createForItem()`.
fn create_for_item(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    construct(&this.get("className")?.text()?, &[order_item])
}
