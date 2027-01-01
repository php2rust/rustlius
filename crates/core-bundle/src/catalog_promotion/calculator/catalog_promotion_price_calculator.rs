//! `CatalogPromotionPriceCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Calculator/CatalogPromotionPriceCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\CatalogPromotionPriceCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\CatalogPromotionPriceCalculatorInterface"])
.import(&[r"Sylius\Component\Core\Model\ChannelPricingInterface", r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface"])
.property("private iterable $priceCalculators")
.method("__construct(iterable $priceCalculators)", constructor)
.method("calculate(\
                 ChannelPricingInterface $channelPricing, CatalogPromotionActionInterface \
                 $action): int", calculate)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("priceCalculators", args[0].clone())?;
    Ok(Value::Null)
}

/// `calculate()`.
fn calculate(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    let action = &args[1];
    for (_, calculator) in this.get("priceCalculators")?.pairs()? {
        if calculator.call("supports", &[action])?.is_truthy() {
            return calculator.call("calculate", &[channel_pricing, action]);
        }
    }
    Err(php::exception(
        r"Sylius\Component\Core\Exception\ActionBasedPriceCalculatorNotFoundException",
        &[],
    )?)
}
