//! `CompositeCartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Context/CompositeCartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Context\CompositeCartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Context\CartContextInterface"])
        .import(&[
            r"Laminas\Stdlib\PriorityQueue",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private PriorityQueue $cartContexts")
        .method("__construct()", constructor)
        .method(
            "addContext(CartContextInterface $cartContext, int $priority = 0): void",
            add_context,
        )
        .method("getCart(): OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "cartContexts",
        construct(r"Laminas\Stdlib\PriorityQueue", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addContext()`.
fn add_context(this: &Value, args: &[Value]) -> Outcome {
    let cart_context = &args[0];
    let priority = &args[1];
    this.get("cartContexts")?
        .call("insert", &[cart_context, priority])?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    for (_, cart_context) in this.get("cartContexts")?.pairs()? {
        match php::attempt(|| cart_context.call("getCart", &[])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Order\Context\CartNotFoundException"],
                ) =>
            {
                continue;
            }
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Component\Order\Context\CartNotFoundException",
        &[],
    )?)
}
