//! `ShippingMethod`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ShippingMethod.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ShippingMethod";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Shipping\Model\ShippingMethod")
        .implements(&[
            r"Sylius\Component\Core\Model\ShippingMethodInterface",
            r"Sylius\Component\Channel\Model\ChannelsAwareInterface",
            r"Sylius\Component\Taxation\Model\TaxableInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Taxation\Model\TaxCategoryInterface",
        ])
        .property("protected $zone")
        .property("protected $taxCategory")
        .property("protected $channels")
        .method("__construct()", constructor)
        .getter("getZone(): ?ZoneInterface", "zone")
        .setter("setZone(?ZoneInterface $zone): void", "zone")
        .getter("getTaxCategory(): ?TaxCategoryInterface", "taxCategory")
        .setter(
            "setTaxCategory(?TaxCategoryInterface $category): void",
            "taxCategory",
        )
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
        r"Sylius\Component\Shipping\Model\ShippingMethod",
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
    Ok(r"Sylius\Component\Shipping\Model\ShippingMethodTranslation".into())
}
