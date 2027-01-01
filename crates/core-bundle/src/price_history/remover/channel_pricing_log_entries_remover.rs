//! `ChannelPricingLogEntriesRemover`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Remover/ChannelPricingLogEntriesRemover.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\PriceHistory\Remover\ChannelPricingLogEntriesRemover";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\PriceHistory\Remover\ChannelPricingLogEntriesRemoverInterface"])
.import(&["DateTimeInterface", r"Doctrine\Persistence\ObjectManager", r"Sylius\Component\Core\Repository\ChannelPricingLogEntryRepositoryInterface", r"Symfony\Component\Clock\ClockInterface", r"Symfony\Component\EventDispatcher\EventDispatcherInterface"])
.property("private ChannelPricingLogEntryRepositoryInterface $channelPricingLogEntriesRepository")
.property("private ObjectManager $channelPricingLogEntriesManager")
.property("private ClockInterface $clock")
.property("private EventDispatcherInterface $eventDispatcher")
.property("private int $batchSize")
.method("__construct(\
                 ChannelPricingLogEntryRepositoryInterface $channelPricingLogEntriesRepository, \
                 ObjectManager $channelPricingLogEntriesManager, ClockInterface $clock, \
                 EventDispatcherInterface $eventDispatcher, int $batchSize = 100)", constructor)
.method("remove(int $fromDays): void", remove)
.method("private getBatch(DateTimeInterface $fromDate): array", get_batch)
.method("private processDeletion(array $deletedChannelPricingLogEntries): void", process_deletion)
.method("private getFromDate(int $fromDays): DateTimeInterface", get_from_date)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelPricingLogEntriesRepository", args[0].clone())?;
    this.set("channelPricingLogEntriesManager", args[1].clone())?;
    this.set("clock", args[2].clone())?;
    this.set("eventDispatcher", args[3].clone())?;
    this.set("batchSize", args[4].clone())?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let from_days = &args[0];
    let mut old_channel_pricing_log_entries;
    let from_date = this.call("getFromDate", &[from_days])?;
    while !same(&Value::from(PhpArray::new()), &{
        old_channel_pricing_log_entries = this.call("getBatch", &[&from_date])?;
        old_channel_pricing_log_entries.clone()
    }) {
        for (_, old_channel_pricing_log_entry) in old_channel_pricing_log_entries.pairs()? {
            this.get("channelPricingLogEntriesManager")?
                .call("remove", &[&old_channel_pricing_log_entry])?;
        }
        this.call("processDeletion", &[&old_channel_pricing_log_entries])?;
    }
    Ok(Value::Null)
}

/// `getBatch()`.
fn get_batch(this: &Value, args: &[Value]) -> Outcome {
    let from_date = &args[0];
    this.get("channelPricingLogEntriesRepository")?
        .call("findOlderThan", &[from_date, &this.get("batchSize")?])
}

/// `processDeletion()`.
fn process_deletion(this: &Value, args: &[Value]) -> Outcome {
    let deleted_channel_pricing_log_entries = &args[0];
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[deleted_channel_pricing_log_entries],
            )?,
            &Value::from("sylius.old_channel_pricing_log_entries.pre_remove"),
        ],
    )?;
    this.get("channelPricingLogEntriesManager")?
        .call("flush", &[])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[deleted_channel_pricing_log_entries],
            )?,
            &Value::from("sylius.old_channel_pricing_log_entries.post_remove"),
        ],
    )?;
    this.get("channelPricingLogEntriesManager")?
        .call("clear", &[])?;
    Ok(Value::Null)
}

/// `getFromDate()`.
fn get_from_date(this: &Value, args: &[Value]) -> Outcome {
    let from_days = &args[0];
    let now = this.get("clock")?.call("now", &[])?;
    now.call(
        "modify",
        &[&php::sprintf(&[&Value::from("-%d days"), from_days])?],
    )
}
