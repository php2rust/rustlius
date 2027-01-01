//! `CustomerAndChannelBasedCartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Context/CustomerAndChannelBasedCartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Context\CustomerAndChannelBasedCartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Context\CartContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Customer\Context\CustomerContextInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private CustomerContextInterface $customerContext")
        .property("private ChannelContextInterface $channelContext")
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(\
                 CustomerContextInterface $customerContext, ChannelContextInterface \
                 $channelContext, OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method("getCart(): OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerContext", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("orderRepository", args[2].clone())?;
    Ok(Value::Null)
}

/// `getCart()`.
fn get_cart(this: &Value, _: &[Value]) -> Outcome {
    let mut channel = Value::Null;
    match php::attempt(|| {
        channel = this.get("channelContext")?.call("getChannel", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Channel\Context\ChannelNotFoundException"],
            ) =>
        {
            return Err(php::exception(
                r"Sylius\Component\Order\Context\CartNotFoundException",
                &[&Value::from(
                    "Sylius was not able to find the cart, as there is no current channel.",
                )],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    let customer = this.get("customerContext")?.call("getCustomer", &[])?;
    if customer.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart, as there is no logged in user.",
            )],
        )?);
    }
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    let cart = this.get("orderRepository")?.call(
        "findLatestNotEmptyCartByChannelAndCustomer",
        &[&channel, &customer],
    )?;
    if cart.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart for currently logged in user.",
            )],
        )?);
    }
    Ok(cart)
}
