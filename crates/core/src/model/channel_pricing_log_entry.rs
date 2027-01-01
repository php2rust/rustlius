//! `ChannelPricingLogEntry`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ChannelPricingLogEntry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ChannelPricingLogEntry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Model\ChannelPricingLogEntryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&["DateTimeInterface"])
        .property("protected $id")
        .property("protected ChannelPricingInterface $channelPricing")
        .property("protected DateTimeInterface $loggedAt")
        .property("protected int $price")
        .property("protected ?int $originalPrice")
        .method(
            "__construct(\
                 ChannelPricingInterface $channelPricing, DateTimeInterface $loggedAt, int \
                 $price, ?int $originalPrice)",
            constructor,
        )
        .getter("getId()", "id")
        .getter(
            "getChannelPricing(): ChannelPricingInterface",
            "channelPricing",
        )
        .getter("getPrice(): int", "price")
        .getter("getOriginalPrice(): ?int", "originalPrice")
        .getter("getLoggedAt(): DateTimeInterface", "loggedAt")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelPricing", args[0].clone())?;
    this.set("loggedAt", args[1].clone())?;
    this.set("price", args[2].clone())?;
    this.set("originalPrice", args[3].clone())?;
    Ok(Value::Null)
}
