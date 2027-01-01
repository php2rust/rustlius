//! `ProductLowestPriceBeforeDiscountProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Processor/ProductLowestPriceBeforeDiscountProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\PriceHistory\Processor\ProductLowestPriceBeforeDiscountProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\PriceHistory\Processor\ProductLowestPriceBeforeDiscountProcessorInterface"])
.import(&[r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface", r"Sylius\Component\Core\Model\ChannelPricingInterface", r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface", r"Sylius\Component\Core\Repository\ChannelPricingLogEntryRepositoryInterface"])
.property("private ChannelPricingLogEntryRepositoryInterface $channelPricingLogEntryRepository")
.property("private ChannelRepositoryInterface $channelRepository")
.method("__construct(\
                 ChannelPricingLogEntryRepositoryInterface $channelPricingLogEntryRepository, \
                 ChannelRepositoryInterface $channelRepository)", constructor)
.method("process(ChannelPricingInterface $channelPricing): void", process)
.method("private isPromotionApplied(ChannelPricingInterface $channelPricing): bool", is_promotion_applied)
.method("private findLowestPriceInPeriod(\
                 ChannelPricingLogEntryInterface $latestLogEntry, int \
                 $lowestPriceForDiscountedProductsCheckingPeriod): ?int", find_lowest_price_in_period)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelPricingLogEntryRepository", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    let channel_price_history_config;
    if !this
        .call("isPromotionApplied", &[channel_pricing])?
        .is_truthy()
    {
        channel_pricing.call("setLowestPriceBeforeDiscount", &[&Value::Null])?;
        return Ok(Value::Null);
    }
    let latest_log_entry = this
        .get("channelPricingLogEntryRepository")?
        .call("findLatestOneByChannelPricing", &[channel_pricing])?;
    if latest_log_entry.is_null() {
        channel_pricing.call("setLowestPriceBeforeDiscount", &[&Value::Null])?;
        return Ok(Value::Null);
    }
    let channel_code = channel_pricing.call("getChannelCode", &[])?;
    assert::string(&[&channel_code])?;
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&channel_code])?;
    if !channel.is_a(r"Sylius\Component\Core\Model\ChannelInterface")
        || ({
            channel_price_history_config = channel.call("getChannelPriceHistoryConfig", &[])?;
            channel_price_history_config.clone()
        })
        .is_null()
    {
        return Ok(Value::Null);
    }
    let lowest_price_in_period = this.call(
        "findLowestPriceInPeriod",
        &[
            &latest_log_entry,
            &channel_price_history_config
                .call("getLowestPriceForDiscountedProductsCheckingPeriod", &[])?,
        ],
    )?;
    channel_pricing.call("setLowestPriceBeforeDiscount", &[&lowest_price_in_period])?;
    Ok(Value::Null)
}

/// `isPromotionApplied()`.
fn is_promotion_applied(_: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    Ok(Value::from(
        !channel_pricing.call("getOriginalPrice", &[])?.is_null()
            && ops::less(
                &channel_pricing.call("getPrice", &[])?,
                &channel_pricing.call("getOriginalPrice", &[])?,
            ),
    ))
}

/// `findLowestPriceInPeriod()`.
fn find_lowest_price_in_period(this: &Value, args: &[Value]) -> Outcome {
    let latest_log_entry = &args[0];
    let lowest_price_for_discounted_products_checking_period = &args[1];
    let logged_at = construct(
        "DateTimeImmutable",
        &[&latest_log_entry
            .call("getLoggedAt", &[])?
            .call("format", &[&Value::from("Y-m-d H:i:s")])?],
    )?;
    let start_date = logged_at.call(
        "sub",
        &[&construct(
            "DateInterval",
            &[&php::sprintf(&[
                &Value::from("P%sD"),
                lowest_price_for_discounted_products_checking_period,
            ])?],
        )?],
    )?;
    this.get("channelPricingLogEntryRepository")?.call(
        "findLowestPriceInPeriod",
        &[
            &latest_log_entry.call("getId", &[])?,
            &latest_log_entry.call("getChannelPricing", &[])?,
            &start_date,
        ],
    )
}
