//! `ChannelSelectorComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Dashboard/ChannelSelectorComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Dashboard\ChannelSelectorComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::component_tools::component_tools)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface"])
        .property("string $channelCode = ''")
        .property("protected readonly ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method("getChannels(): array", get_channels)
        .method("changeChannel(string $channelCode): void", change_channel)
        .method("getChannelName(): string", get_channel_name)
        .attribute("", "AsLiveComponent", &[])
        .attribute("$channelCode", "LiveProp", &[])
        .attribute(
            "getChannels",
            "ExposeInTemplate",
            &[("name", "channels".into())],
        )
        .attribute("changeChannel", "LiveAction", &[])
        .attribute("changeChannel($channelCode)", "LiveArg", &[])
        .attribute(
            "getChannelName",
            "ExposeInTemplate",
            &[("name", "channel_name".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getChannels()`.
fn get_channels(this: &Value, _: &[Value]) -> Outcome {
    this.get("channelRepository")?.call("findEnabled", &[])
}

/// `changeChannel()`.
fn change_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel_code = &args[0];
    this.set("channelCode", channel_code.clone())?;
    this.call(
        "emit",
        &[
            &Value::from("sylius:admin:channel_changed"),
            &Value::from(php_array!["channelCode" => channel_code.clone()]),
        ],
    )?;
    Ok(Value::Null)
}

/// `getChannelName()`.
fn get_channel_name(this: &Value, _: &[Value]) -> Outcome {
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&this.get("channelCode")?])?;
    Ok(if channel.is_truthy() {
        channel.call("getName", &[])?
    } else {
        "".into()
    })
}
