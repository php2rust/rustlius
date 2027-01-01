//! `ProcessLowestPricesOnChannelPriceHistoryConfigChangeObserver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EntityObserver/ProcessLowestPricesOnChannelPriceHistoryConfigChangeObserver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\ProcessLowestPricesOnChannelPriceHistoryConfigChangeObserver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\EntityObserverInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\PriceHistory\CommandDispatcher\ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface", r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface"])
.property("private array $configsCurrentlyProcessed = []")
.property("private ChannelRepositoryInterface $channelRepository")
.property("private ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface $commandDispatcher")
.method("__construct(\
                 ChannelRepositoryInterface $channelRepository, \
                 ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface \
                 $commandDispatcher)", constructor)
.method("onChange(object $entity): void", on_change)
.method("supports(object $entity): bool", supports)
.method("observedFields(): array", observed_fields)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("commandDispatcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `onChange()`.
fn on_change(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    assert::is_instance_of(&[
        entity,
        &Value::from(r"Sylius\Component\Core\Model\ChannelPriceHistoryConfigInterface"),
    ])?;
    let channel = this.get("channelRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["channelPriceHistoryConfig" => entity.clone()],
        )],
    )?;
    if channel.is_null() {
        return Ok(Value::Null);
    }
    this.set(
        "configsCurrentlyProcessed",
        Value::from(php_array![php::key(&entity.call("getId", &[])?)? => true]),
    )?;
    this.get("commandDispatcher")?
        .call("applyWithinChannel", &[&channel])?;
    this.unset_item("configsCurrentlyProcessed", &entity.call("getId", &[])?)?;
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    Ok(Value::from(
        entity.is_a(r"Sylius\Component\Core\Model\ChannelPriceHistoryConfigInterface")
            && !entity.call("getId", &[])?.is_null()
            && !this
                .get("configsCurrentlyProcessed")?
                .has_item(&entity.call("getId", &[])?)?,
    ))
}

/// `observedFields()`.
fn observed_fields(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        "lowestPriceForDiscountedProductsCheckingPeriod"
    ]))
}
