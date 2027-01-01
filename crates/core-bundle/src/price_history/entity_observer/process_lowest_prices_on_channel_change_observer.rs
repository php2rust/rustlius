//! `ProcessLowestPricesOnChannelChangeObserver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EntityObserver/ProcessLowestPricesOnChannelChangeObserver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\ProcessLowestPricesOnChannelChangeObserver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\EntityObserverInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\PriceHistory\CommandDispatcher\ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface", r"Sylius\Component\Core\Model\ChannelInterface"])
.property("private array $channelsCurrentlyProcessed = []")
.property("private ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface $commandDispatcher")
.method("__construct(\
                 ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface \
                 $commandDispatcher)", constructor)
.method("onChange(object $entity): void", on_change)
.method("supports(object $entity): bool", supports)
.method("observedFields(): array", observed_fields)
.method("private hasNewPriceHistoryConfig(ChannelInterface $channel): bool", has_new_price_history_config)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("commandDispatcher", args[0].clone())?;
    Ok(Value::Null)
}

/// `onChange()`.
fn on_change(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    assert::is_instance_of(&[
        entity,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    this.set(
        "channelsCurrentlyProcessed",
        Value::from(php_array![php::key(&php::strval(&entity.call("getCode", &[])?)?)? => true]),
    )?;
    this.get("commandDispatcher")?
        .call("applyWithinChannel", &[entity])?;
    this.unset_item(
        "channelsCurrentlyProcessed",
        &php::strval(&entity.call("getCode", &[])?)?,
    )?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    Ok(Value::from(
        entity.is_a(r"Sylius\Component\Core\Model\ChannelInterface")
            && !this
                .get("channelsCurrentlyProcessed")?
                .has_item(&entity.call("getCode", &[])?)?
            && this
                .call("hasNewPriceHistoryConfig", &[entity])?
                .is_truthy(),
    ))
}

/// `observedFields()`.
fn observed_fields(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["channelPriceHistoryConfig"]))
}

/// `hasNewPriceHistoryConfig()`.
fn has_new_price_history_config(_: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let config;
    Ok(Value::from(
        !({
            config = channel.call("getChannelPriceHistoryConfig", &[])?;
            config.clone()
        })
        .is_null()
            && config.call("getId", &[])?.is_null(),
    ))
}
