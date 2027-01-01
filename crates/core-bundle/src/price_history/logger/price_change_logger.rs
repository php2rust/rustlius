//! `PriceChangeLogger`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Logger/PriceChangeLogger.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\PriceHistory\Logger\PriceChangeLogger";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\PriceHistory\Logger\PriceChangeLoggerInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Core\Factory\ChannelPricingLogEntryFactoryInterface",
            r"Sylius\Component\Core\Model\ChannelPricingInterface",
            r"Symfony\Component\Clock\ClockInterface",
        ])
        .property("private ChannelPricingLogEntryFactoryInterface $logEntryFactory")
        .property("private ObjectManager $logEntryManager")
        .property("private ClockInterface $clock")
        .method(
            "__construct(\
                 ChannelPricingLogEntryFactoryInterface $logEntryFactory, ObjectManager \
                 $logEntryManager, ClockInterface $clock)",
            constructor,
        )
        .method("log(ChannelPricingInterface $channelPricing): void", log)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("logEntryFactory", args[0].clone())?;
    this.set("logEntryManager", args[1].clone())?;
    this.set("clock", args[2].clone())?;
    Ok(Value::Null)
}

/// `log()`.
fn log(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    assert::not_null(&[&channel_pricing.call("getPrice", &[])?])?;
    let log_entry = this.get("logEntryFactory")?.call(
        "create",
        &[
            channel_pricing,
            &call_static(
                "DateTime",
                "createFromImmutable",
                &[&this.get("clock")?.call("now", &[])?],
            )?,
            &channel_pricing.call("getPrice", &[])?,
            &channel_pricing.call("getOriginalPrice", &[])?,
        ],
    )?;
    this.get("logEntryManager")?
        .call("persist", &[&log_entry])?;
    Ok(Value::Null)
}
