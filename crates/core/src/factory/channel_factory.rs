//! `ChannelFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Factory/ChannelFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Factory\ChannelFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Channel\Factory\ChannelFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $decoratedFactory")
        .property("private string $defaultCalculationStrategy")
        .property("private FactoryInterface $channelPriceHistoryConfigFactory")
        .method(
            "__construct(\
                 FactoryInterface $decoratedFactory, string $defaultCalculationStrategy, \
                 FactoryInterface $channelPriceHistoryConfigFactory)",
            constructor,
        )
        .method("createNew(): ChannelInterface", create_new)
        .method("createNamed(string $name): ChannelInterface", create_named)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedFactory", args[0].clone())?;
    this.set("defaultCalculationStrategy", args[1].clone())?;
    this.set("channelPriceHistoryConfigFactory", args[2].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("decoratedFactory")?.call("createNew", &[])?;
    channel.call(
        "setTaxCalculationStrategy",
        &[&this.get("defaultCalculationStrategy")?],
    )?;
    let channel_price_history_config = this
        .get("channelPriceHistoryConfigFactory")?
        .call("createNew", &[])?;
    channel.call(
        "setChannelPriceHistoryConfig",
        &[&channel_price_history_config],
    )?;
    Ok(channel)
}

/// `createNamed()`.
fn create_named(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let channel = this.call("createNew", &[])?;
    channel.call("setName", &[name])?;
    Ok(channel)
}
