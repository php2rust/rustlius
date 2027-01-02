//! `NewOrdersComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard/NewOrdersComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\NewOrdersComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        ])
        .property("int $limit = 5")
        .property("string $channelCode")
        .property("protected readonly OrderRepositoryInterface $orderRepository")
        .property("protected readonly ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, ChannelRepositoryInterface \
                 $channelRepository)",
            constructor,
        )
        .method("getNewOrders(): array", get_new_orders)
        .setter("changeChannel(string $channelCode): void", "channelCode")
        .method("private getChannel(): ChannelInterface", get_channel)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "getNewOrders",
            "ExposeInTemplate",
            &[("name", "new_orders".into())],
        )
        .attribute(
            "changeChannel",
            "LiveListener",
            &[("0", "sylius:admin:channel_changed".into())],
        )
        .attribute("changeChannel($channelCode)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderRepository", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `getNewOrders()`.
fn get_new_orders(this: &Value, _: &[Value]) -> Outcome {
    this.get("orderRepository")?.call(
        "findLatestInChannel",
        &[&this.get("limit")?, &this.call("getChannel", &[])?],
    )
}

/// `getChannel()`.
fn get_channel(this: &Value, _: &[Value]) -> Outcome {
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&this.get("channelCode")?])?;
    if channel.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Channel with code \"%s\" does not exist."),
                &this.get("channelCode")?,
            ])?],
        )?);
    }
    Ok(channel)
}
