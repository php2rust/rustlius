//! `ApplyLowestPriceOnChannelPricingsHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/CommandHandler/ApplyLowestPriceOnChannelPricingsHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\PriceHistory\CommandHandler\ApplyLowestPriceOnChannelPricingsHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\PriceHistory\Command\ApplyLowestPriceOnChannelPricings", r"Sylius\Bundle\CoreBundle\PriceHistory\Processor\ProductLowestPriceBeforeDiscountProcessorInterface", r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
.property("private ProductLowestPriceBeforeDiscountProcessorInterface $productLowestPriceBeforeDiscountProcessor")
.property("private RepositoryInterface $channelPricingRepository")
.method("__construct(\
                 ProductLowestPriceBeforeDiscountProcessorInterface \
                 $productLowestPriceBeforeDiscountProcessor, RepositoryInterface \
                 $channelPricingRepository)", constructor)
.method("__invoke(ApplyLowestPriceOnChannelPricings $applyLowestPriceOnChannelPricings): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productLowestPriceBeforeDiscountProcessor", args[0].clone())?;
    this.set("channelPricingRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let apply_lowest_price_on_channel_pricings = &args[0];
    let channel_pricings = this.get("channelPricingRepository")?.call(
        "findBy",
        &[&Value::from(
            php_array!["id" => apply_lowest_price_on_channel_pricings.get("channelPricingIds")?],
        )],
    )?;
    for (_, channel_pricing) in channel_pricings.pairs()? {
        this.get("productLowestPriceBeforeDiscountProcessor")?
            .call("process", &[&channel_pricing])?;
    }
    Ok(Value::Null)
}
