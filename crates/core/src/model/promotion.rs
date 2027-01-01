//! `Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Promotion.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Promotion";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Promotion\Model\Promotion")
        .implements(&[
            r"Sylius\Component\Core\Model\PromotionInterface",
            r"Sylius\Resource\Model\VersionedInterface",
            r"Sylius\Component\Channel\Model\ChannelsAwareInterface",
        ])
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $version = 1")
        .property("protected $channels")
        .method("__construct()", constructor)
        .method("getChannels(): Collection", get_channels)
        .method(
            r"addChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            add_channel,
        )
        .method(
            r"removeChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            remove_channel,
        )
        .contains(
            r"hasChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): bool",
            "channels",
        )
        .method("getVersion(): ?int", get_version)
        .method("setVersion(?int $version): void", set_version)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Promotion\Model\Promotion",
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

/// `getVersion()`.
fn get_version(this: &Value, _: &[Value]) -> Outcome {
    php::trigger_deprecation(&[
        &Value::from("sylius/core"),
        &Value::from("2.3"),
        &Value::from(
            "The \"%s()\" method is deprecated since Sylius 2.3 and will be removed in \
                 Sylius 3.0.",
        ),
        &Value::from(r"Sylius\Component\Core\Model\Promotion::getVersion"),
    ])?;
    this.get("version")
}

/// `setVersion()`.
fn set_version(this: &Value, args: &[Value]) -> Outcome {
    let version = &args[0];
    php::trigger_deprecation(&[
        &Value::from("sylius/core"),
        &Value::from("2.3"),
        &Value::from(
            "The \"%s()\" method is deprecated since Sylius 2.3 and will be removed in \
                 Sylius 3.0.",
        ),
        &Value::from(r"Sylius\Component\Core\Model\Promotion::setVersion"),
    ])?;
    this.set("version", version.clone())?;
    Ok(Value::Null)
}
