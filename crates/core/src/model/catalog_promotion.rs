//! `CatalogPromotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/CatalogPromotion.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\CatalogPromotion";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Promotion\Model\CatalogPromotion")
        .implements(&[
            r"Sylius\Component\Core\Model\CatalogPromotionInterface",
            r"Sylius\Component\Channel\Model\ChannelsAwareInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected Collection $channels")
        .method("__construct()", constructor)
        .method("getChannels(): Collection", get_channels)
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
        r"Sylius\Component\Promotion\Model\CatalogPromotion",
        "__construct",
        &[],
    )?;
    this.set("channels", collection::empty())?;
    Ok(Value::Null)
}

/// `getChannels()`.
fn get_channels(this: &Value, _: &[Value]) -> Outcome {
    this.get("channels")
}

/// `addChannel()`.
fn add_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    assert::is_instance_of(&[
        channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    if !this.call("hasChannel", &[channel])?.is_truthy() {
        this.get("channels")?.call("add", &[channel])?;
    }
    Ok(Value::Null)
}

/// `removeChannel()`.
fn remove_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    assert::is_instance_of(&[
        channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    if this.call("hasChannel", &[channel])?.is_truthy() {
        this.get("channels")?.call("removeElement", &[channel])?;
    }
    Ok(Value::Null)
}

/// `getTranslationClass()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_translation_class(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Component\Promotion\Model\CatalogPromotionTranslation".into())
}
