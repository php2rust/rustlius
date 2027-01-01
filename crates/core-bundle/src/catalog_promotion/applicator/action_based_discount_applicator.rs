//! `ActionBasedDiscountApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Applicator/ActionBasedDiscountApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Applicator\ActionBasedDiscountApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Applicator\ActionBasedDiscountApplicatorInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Calculator\CatalogPromotionPriceCalculatorInterface", r"Sylius\Component\Core\Model\CatalogPromotionInterface", r"Sylius\Component\Core\Model\ChannelPricingInterface", r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface"])
.property("private CatalogPromotionPriceCalculatorInterface $priceCalculator")
.property("private iterable $discountApplicatorCriteria")
.method("__construct(\
                 CatalogPromotionPriceCalculatorInterface $priceCalculator, iterable \
                 $discountApplicatorCriteria)", constructor)
.method("applyDiscountOnChannelPricing(\
                 CatalogPromotionInterface $catalogPromotion, CatalogPromotionActionInterface \
                 $action, ChannelPricingInterface $channelPricing): void", apply_discount_on_channel_pricing)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("priceCalculator", args[0].clone())?;
    this.set("discountApplicatorCriteria", args[1].clone())?;
    Ok(Value::Null)
}

/// `applyDiscountOnChannelPricing()`.
fn apply_discount_on_channel_pricing(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    let action = &args[1];
    let channel_pricing = &args[2];
    let mut price = Value::Null;
    for (_, applicator_criterion) in this.get("discountApplicatorCriteria")?.pairs()? {
        if !applicator_criterion.call("isApplicable", &[catalog_promotion, &Value::from(php_array!["channelPricing" => channel_pricing.clone(), "action" => action.clone()])])?.is_truthy() {
return Ok(Value::Null);
}
    }
    if channel_pricing
        .call("getAppliedPromotions", &[])?
        .call("isEmpty", &[])?
        .is_truthy()
        && !channel_pricing.call("getOriginalPrice", &[])?.is_null()
    {
        channel_pricing.call(
            "setPrice",
            &[&channel_pricing.call("getOriginalPrice", &[])?],
        )?;
    }
    match php::attempt(|| {
        price = this
            .get("priceCalculator")?
            .call("calculate", &[channel_pricing, action])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Core\Exception\ActionBasedPriceCalculatorNotFoundException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
    if channel_pricing.call("getOriginalPrice", &[])?.is_null() {
        channel_pricing.call(
            "setOriginalPrice",
            &[&channel_pricing.call("getPrice", &[])?],
        )?;
    }
    channel_pricing.call("setPrice", &[&price])?;
    channel_pricing.call("addAppliedPromotion", &[catalog_promotion])?;
    Ok(Value::Null)
}
