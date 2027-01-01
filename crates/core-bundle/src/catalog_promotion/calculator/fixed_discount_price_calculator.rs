//! `FixedDiscountPriceCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Calculator/FixedDiscountPriceCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\FixedDiscountPriceCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\ActionBasedPriceCalculatorInterface"])
.import(&[r"Sylius\Component\Core\Model\ChannelPricingInterface", r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface"])
.method("supports(CatalogPromotionActionInterface $action): bool", supports)
.method("calculate(\
                 ChannelPricingInterface $channelPricing, CatalogPromotionActionInterface \
                 $action): int", calculate)
.method("private provideMinimumPrice(ChannelPricingInterface $channelPricing): int", provide_minimum_price)
.register();
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    Ok(Value::from(same(
        &action.call("getType", &[])?,
        &Value::from("fixed_discount"),
    )))
}

/// `calculate()`.
fn calculate(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    let action = &args[1];
    if !action
        .call("getConfiguration", &[])?
        .has_item(&channel_pricing.call("getChannelCode", &[])?)?
    {
        return channel_pricing.call("getPrice", &[]);
    }
    let price = ops::sub(
        &channel_pricing.call("getPrice", &[])?,
        &action
            .call("getConfiguration", &[])?
            .item(&channel_pricing.call("getChannelCode", &[])?)?
            .item(&Value::from("amount"))?,
    )?;
    let minimum_price = this.call("provideMinimumPrice", &[channel_pricing])?;
    if ops::less(&price, &minimum_price) {
        return Ok(minimum_price);
    }
    Ok(price)
}

/// `provideMinimumPrice()`.
fn provide_minimum_price(_: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    if !ops::less(
        &Value::from(0),
        &channel_pricing.call("getMinimumPrice", &[])?,
    ) {
        return Ok(Value::from(0));
    }
    channel_pricing.call("getMinimumPrice", &[])
}
