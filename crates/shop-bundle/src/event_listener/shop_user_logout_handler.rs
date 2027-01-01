//! `ShopUserLogoutHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/ShopUserLogoutHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\ShopUserLogoutHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Storage\CartStorageInterface",
        ])
        .property("private ChannelContextInterface $channelContext")
        .property("private CartStorageInterface $cartStorage")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, CartStorageInterface $cartStorage)",
            constructor,
        )
        .method("onLogout(): void", on_logout)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("cartStorage", args[1].clone())?;
    Ok(Value::Null)
}

/// `onLogout()`.
fn on_logout(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    this.get("cartStorage")?
        .call("removeForChannel", &[&channel])?;
    Ok(Value::Null)
}
