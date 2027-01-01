//! `UserImpersonatedListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/UserImpersonatedListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\UserImpersonatedListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\UserBundle\Event\UserEvent",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Core\Storage\CartStorageInterface",
        ])
        .property("private CartStorageInterface $cartStorage")
        .property("private ChannelContextInterface $channelContext")
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(\
                 CartStorageInterface $cartStorage, ChannelContextInterface $channelContext, \
                 OrderRepositoryInterface $orderRepository)",
            constructor,
        )
        .method(
            "onUserImpersonated(UserEvent $event): void",
            on_user_impersonated,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartStorage", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("orderRepository", args[2].clone())?;
    Ok(Value::Null)
}

/// `onUserImpersonated()`.
fn on_user_impersonated(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        return Ok(Value::Null);
    }
    let customer = user.call("getCustomer", &[])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    let cart = this
        .get("orderRepository")?
        .call("findLatestCartByChannelAndCustomer", &[&channel, &customer])?;
    if cart.is_null() {
        this.get("cartStorage")?
            .call("removeForChannel", &[&channel])?;
        return Ok(Value::Null);
    }
    this.get("cartStorage")?
        .call("setForChannel", &[&channel, &cart])?;
    Ok(Value::Null)
}
