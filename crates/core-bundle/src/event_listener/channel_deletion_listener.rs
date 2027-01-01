//! `ChannelDeletionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ChannelDeletionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\ChannelDeletionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Component\Channel\Checker\ChannelDeletionCheckerInterface", r"Sylius\Component\Channel\Model\ChannelInterface", r"Sylius\Component\Core\ShippingMethod\Updater\ChannelAwareShippingMethodUpdaterInterface", r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent"])
.property("private ChannelDeletionCheckerInterface $channelDeletionChecker")
.property("private ChannelAwareShippingMethodUpdaterInterface $shippingMethodUpdater")
.method("__construct(\
                 ChannelDeletionCheckerInterface $channelDeletionChecker, \
                 ChannelAwareShippingMethodUpdaterInterface $shippingMethodUpdater)", constructor)
.method("onChannelPreDelete(GenericEvent $event): void", on_channel_pre_delete)
.method("removeChannelConfigurationFromShippingMethods(GenericEvent $event): void", remove_channel_configuration_from_shipping_methods)
.method("private getChannel(GenericEvent $event): ChannelInterface", get_channel)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelDeletionChecker", args[0].clone())?;
    this.set("shippingMethodUpdater", args[1].clone())?;
    Ok(Value::Null)
}

/// `onChannelPreDelete()`.
fn on_channel_pre_delete(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let channel = this.call("getChannel", &[event])?;
    if !this
        .get("channelDeletionChecker")?
        .call("isDeletable", &[&channel])?
        .is_truthy()
    {
        event.call("stop", &[&Value::from("sylius.channel.delete_error")])?;
    }
    Ok(Value::Null)
}

/// `removeChannelConfigurationFromShippingMethods()`.
fn remove_channel_configuration_from_shipping_methods(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let channel = this.call("getChannel", &[event])?;
    let channel_code = channel.call("getCode", &[])?;
    if channel_code.is_null() {
        return Ok(Value::Null);
    }
    this.get("shippingMethodUpdater")?.call(
        "removeChannelConfigurationFromShippingMethods",
        &[&channel_code],
    )?;
    Ok(Value::Null)
}

/// `getChannel()`.
fn get_channel(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let channel = event.call("getSubject", &[])?;
    if !channel.is_a(r"Sylius\Component\Channel\Model\ChannelInterface") {
        return Err(resource::exception::unexpected_type(&[
            &channel,
            &Value::from(r"Sylius\Component\Channel\Model\ChannelInterface"),
        ])?);
    }
    Ok(channel)
}
