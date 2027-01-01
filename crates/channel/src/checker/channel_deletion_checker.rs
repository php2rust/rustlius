//! `ChannelDeletionChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Checker/ChannelDeletionChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Checker\ChannelDeletionChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Checker\ChannelDeletionCheckerInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method("isDeletable(ChannelInterface $channel): bool", is_deletable)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isDeletable()`.
fn is_deletable(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if !channel.call("isEnabled", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    let enabled_channels = this.get("channelRepository")?.call("findEnabled", &[])?;
    Ok(Value::from(ops::less(
        &Value::from(1),
        &php::count(&[&enabled_channels])?,
    )))
}
