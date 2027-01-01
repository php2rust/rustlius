//! `SessionBasedCartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Context/SessionBasedCartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Context\SessionBasedCartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Context\CartContextInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Order\Repository\OrderRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Session\SessionInterface",
        ])
        .property("private SessionInterface $session")
        .property("private string $sessionKeyName")
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(\
                 SessionInterface $session, string $sessionKeyName, OrderRepositoryInterface \
                 $orderRepository)",
            constructor,
        )
        .method("getCart(): OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("session", args[0].clone())?;
    this.set("sessionKeyName", args[1].clone())?;
    this.set("orderRepository", args[2].clone())?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("session")?
        .call("has", &[&this.get("sessionKeyName")?])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart in session",
            )],
        )?);
    }
    let cart = this.get("orderRepository")?.call(
        "findCartById",
        &[&this
            .get("session")?
            .call("get", &[&this.get("sessionKeyName")?])?],
    )?;
    if cart.is_null() {
        this.get("session")?
            .call("remove", &[&this.get("sessionKeyName")?])?;
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart in session",
            )],
        )?);
    }
    Ok(cart)
}
