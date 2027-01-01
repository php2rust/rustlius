//! `CartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Context/CartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Context\CartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Context\CartContextInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $cartFactory")
        .method("__construct(FactoryInterface $cartFactory)", constructor)
        .method("getCart(): OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    this.get("cartFactory")?.call("createNew", &[])
}
