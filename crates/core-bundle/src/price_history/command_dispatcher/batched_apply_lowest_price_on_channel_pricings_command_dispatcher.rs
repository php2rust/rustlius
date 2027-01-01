//! `BatchedApplyLowestPriceOnChannelPricingsCommandDispatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/CommandDispatcher/BatchedApplyLowestPriceOnChannelPricingsCommandDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\PriceHistory\CommandDispatcher\BatchedApplyLowestPriceOnChannelPricingsCommandDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\PriceHistory\CommandDispatcher\ApplyLowestPriceOnChannelPricingsCommandDispatcherInterface"])
.import(&[r"Sylius\Component\Core\Model\ChannelInterface", r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface", r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private RepositoryInterface $channelPricingRepository")
.property("private MessageBusInterface $commandBus")
.property("private int $batchSize")
.method("__construct(\
                 RepositoryInterface $channelPricingRepository, MessageBusInterface \
                 $commandBus, int $batchSize)", constructor)
.method("applyWithinChannel(ChannelInterface $channel): void", apply_within_channel)
.method("private getIdsBatch(ChannelInterface $channel, int $limit, int $offset): array", get_ids_batch)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelPricingRepository", args[0].clone())?;
    this.set("commandBus", args[1].clone())?;
    this.set("batchSize", args[2].clone())?;
    Ok(Value::Null)
}

/// `applyWithinChannel()`.
fn apply_within_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let mut channel_pricings_ids;
    let limit = this.get("batchSize")?;
    let mut offset = Value::from(0);
    while !same(&Value::from(PhpArray::new()), &{
        channel_pricings_ids = this.call("getIdsBatch", &[channel, &limit, &offset])?;
        channel_pricings_ids.clone()
    }) {
        this.get("commandBus")?.call(
            "dispatch",
            &[&construct(
                r"Sylius\Bundle\CoreBundle\PriceHistory\Command\ApplyLowestPriceOnChannelPricings",
                &[&channel_pricings_ids],
            )?],
        )?;
        offset = ops::add(&offset, &limit)?;
    }
    Ok(Value::Null)
}

/// `getIdsBatch()`.
fn get_ids_batch(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let limit = &args[1];
    let offset = &args[2];
    let channel_pricings = this.get("channelPricingRepository")?.call(
        "findBy",
        &[
            &Value::from(php_array!["channelCode" => channel.call("getCode", &[])?]),
            &Value::from(php_array!["id" => "ASC"]),
            limit,
            offset,
        ],
    )?;
    collection::from(&channel_pricings)?
        .call(
            "map",
            &[&php::closure(move |args| {
                let channel_pricing = &args[0];
                channel_pricing.call("getId", &[])
            })],
        )?
        .call("getValues", &[])
}
