//! `SessionAndChannelBasedCartContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Context/SessionAndChannelBasedCartContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Context\SessionAndChannelBasedCartContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Context\CartContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Storage\CartStorageInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
        ])
        .property("private CartStorageInterface $cartStorage")
        .property("private ChannelContextInterface $channelContext")
        .method(
            "__construct(\
                 CartStorageInterface $cartStorage, ChannelContextInterface $channelContext)",
            constructor,
        )
        .method("getCart(): OrderInterface", get_cart)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartStorage", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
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
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Sylius\Component\Order\Context\CartNotFoundException",
                &[&Value::Null, &exception],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    if !this
        .get("cartStorage")?
        .call("hasForChannel", &[&channel])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart in session",
            )],
        )?);
    }
    let cart = this
        .get("cartStorage")?
        .call("getForChannel", &[&channel])?;
    if cart.is_null() {
        this.get("cartStorage")?
            .call("removeForChannel", &[&channel])?;
        return Err(php::exception(
            r"Sylius\Component\Order\Context\CartNotFoundException",
            &[&Value::from(
                "Sylius was not able to find the cart in session",
            )],
        )?);
    }
    Ok(cart)
}
