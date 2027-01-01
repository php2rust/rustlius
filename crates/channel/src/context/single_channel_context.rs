//! `SingleChannelContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/SingleChannelContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Context\SingleChannelContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Context\ChannelContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method("getChannel(): ChannelInterface", get_channel)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getChannel()`.
fn get_channel(this: &Value, _: &[Value]) -> Outcome {
    let channels_count = this.get("channelRepository")?.call("countAll", &[])?;
    if !same(&Value::from(1), &channels_count) {
        return Err(php::exception(
            r"Sylius\Component\Channel\Context\ChannelNotFoundException",
            &[],
        )?);
    }
    let channel = this
        .get("channelRepository")?
        .call("findOneBy", &[&Value::from(PhpArray::new())])?;
    Ok(channel)
}
