//! `ApplyLowestPriceOnChannelPricings`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/Command/ApplyLowestPriceOnChannelPricings.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\PriceHistory\Command\ApplyLowestPriceOnChannelPricings";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("array $channelPricingIds")
        .method("__construct(array $channelPricingIds)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelPricingIds", args[0].clone())?;
    Ok(Value::Null)
}
