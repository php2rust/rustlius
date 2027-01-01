//! `PaymentMethod`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/PaymentMethod.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\PaymentMethod";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Payment\Model\PaymentMethod")
        .implements(&[
            r"Sylius\Component\Core\Model\PaymentMethodInterface",
            r"Sylius\Component\Channel\Model\ChannelsAwareInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $channels")
        .method("__construct()", constructor)
        .getter("getChannels(): Collection", "channels")
        .contains(
            r"hasChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): bool",
            "channels",
        )
        .method(
            r"addChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            add_channel,
        )
        .method(
            r"removeChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            remove_channel,
        )
        .method(
            "static getTranslationClass(): string",
            get_translation_class,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Payment\Model\PaymentMethod",
        "__construct",
        &[],
    )?;
    this.set("channels", collection::empty())?;
    Ok(Value::Null)
}

/// `addChannel()`.
fn add_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if !this.call("hasChannel", &[channel])?.is_truthy() {
        this.get("channels")?.call("add", &[channel])?;
    }
    Ok(Value::Null)
}

/// `removeChannel()`.
fn remove_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if this.call("hasChannel", &[channel])?.is_truthy() {
        this.get("channels")?.call("removeElement", &[channel])?;
    }
    Ok(Value::Null)
}

/// `getTranslationClass()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_translation_class(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Component\Payment\Model\PaymentMethodTranslation".into())
}
