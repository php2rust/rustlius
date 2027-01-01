//! `CompositeChannelContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/CompositeChannelContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Context\CompositeChannelContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Context\ChannelContextInterface"])
        .import(&[
            r"Laminas\Stdlib\PriorityQueue",
            r"Sylius\Component\Channel\Model\ChannelInterface",
        ])
        .property("private PriorityQueue $channelContexts")
        .method("__construct()", constructor)
        .method(
            "addContext(ChannelContextInterface $channelContext, int $priority = 0): void",
            add_context,
        )
        .method("getChannel(): ChannelInterface", get_channel)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "channelContexts",
        construct(r"Laminas\Stdlib\PriorityQueue", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addContext()`.
fn add_context(this: &Value, args: &[Value]) -> Outcome {
    let channel_context = &args[0];
    let priority = &args[1];
    this.get("channelContexts")?
        .call("insert", &[channel_context, priority])?;
    Ok(Value::Null)
}

/// `getChannel()`.
fn get_channel(this: &Value, _: &[Value]) -> Outcome {
    for (_, channel_context) in this.get("channelContexts")?.pairs()? {
        match php::attempt(|| channel_context.call("getChannel", &[])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Channel\Context\ChannelNotFoundException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Component\Channel\Context\ChannelNotFoundException",
        &[],
    )?)
}
