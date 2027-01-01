//! `CartSessionStorage`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Storage/CartSessionStorage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Storage\CartSessionStorage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Storage\CartStorageInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private RequestStack $requestStack")
        .property("private string $sessionKeyName")
        .property("private OrderRepositoryInterface $orderRepository")
        .method(
            "__construct(\
                 RequestStack $requestStack, string $sessionKeyName, OrderRepositoryInterface \
                 $orderRepository)",
            constructor,
        )
        .method(
            "hasForChannel(ChannelInterface $channel): bool",
            has_for_channel,
        )
        .method(
            "getForChannel(ChannelInterface $channel): ?OrderInterface",
            get_for_channel,
        )
        .method(
            "setForChannel(ChannelInterface $channel, OrderInterface $cart): void",
            set_for_channel,
        )
        .method(
            "removeForChannel(ChannelInterface $channel): void",
            remove_for_channel,
        )
        .method(
            "private getCartKeyName(ChannelInterface $channel): string",
            get_cart_key_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("sessionKeyName", args[1].clone())?;
    this.set("orderRepository", args[2].clone())?;
    Ok(Value::Null)
}

/// `hasForChannel()`.
fn has_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    match php::attempt(|| {
        this.get("requestStack")?
            .call("getSession", &[])?
            .call("has", &[&this.call("getCartKeyName", &[channel])?])
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\HttpFoundation\Exception\SessionNotFoundException"],
            ) =>
        {
            return Ok(Value::from(false));
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getForChannel()`.
fn get_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if this.call("hasForChannel", &[channel])?.is_truthy() {
        let cart_id = this
            .get("requestStack")?
            .call("getSession", &[])?
            .call("get", &[&this.call("getCartKeyName", &[channel])?])?;
        return this
            .get("orderRepository")?
            .call("findCartByChannel", &[&cart_id, channel]);
    }
    Ok(Value::Null)
}

/// `setForChannel()`.
fn set_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let cart = &args[1];
    this.get("requestStack")?.call("getSession", &[])?.call(
        "set",
        &[
            &this.call("getCartKeyName", &[channel])?,
            &cart.call("getId", &[])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `removeForChannel()`.
fn remove_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    this.get("requestStack")?
        .call("getSession", &[])?
        .call("remove", &[&this.call("getCartKeyName", &[channel])?])?;
    Ok(Value::Null)
}

/// `getCartKeyName()`.
fn get_cart_key_name(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    php::sprintf(&[
        &Value::from("%s.%s"),
        &this.get("sessionKeyName")?,
        &channel.call("getCode", &[])?,
    ])
}
