//! `PendingActionCountComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard/PendingActionCountComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\PendingActionCountComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Bundle\AdminBundle\PendingAction\Provider\PendingActionCountProviderInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
        ])
        .property("string $channelCode")
        .property("protected readonly ChannelRepositoryInterface $channelRepository")
        .property("protected readonly PendingActionCountProviderInterface $pendingActionProvider")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, \
                 PendingActionCountProviderInterface $pendingActionProvider)",
            constructor,
        )
        .method("getCount(): int", get_count)
        .method("getChannel(): ChannelInterface", get_channel)
        .setter("changeChannel(string $channelCode): void", "channelCode")
        .attribute("getCount", "ExposeInTemplate", &[("0", "count".into())])
        .attribute("getChannel", "ExposeInTemplate", &[("0", "channel".into())])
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
    this.set("channelRepository", args[0].clone())?;
    this.set("pendingActionProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `getCount()`.
fn get_count(this: &Value, _: &[Value]) -> Outcome {
    this.get("pendingActionProvider")?
        .call("count", &[&this.call("getChannel", &[])?])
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
