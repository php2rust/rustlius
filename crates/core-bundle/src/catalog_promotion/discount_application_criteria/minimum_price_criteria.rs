//! `MinimumPriceCriteria`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/DiscountApplicationCriteria/MinimumPriceCriteria.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\DiscountApplicationCriteria\MinimumPriceCriteria";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\PromotionBundle\DiscountApplicationCriteria\DiscountApplicationCriteriaInterface"])
.import(&[r"Sylius\Component\Promotion\Model\CatalogPromotionInterface"])
.method("isApplicable(CatalogPromotionInterface $catalogPromotion, array $context): bool", is_applicable)
.register();
}

/// `isApplicable()`.
fn is_applicable(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[1];
    assert::key_exists(&[context, &Value::from("channelPricing")])?;
    assert::is_instance_of(&[
        &context.item(&Value::from("channelPricing"))?,
        &Value::from(r"Sylius\Component\Core\Model\ChannelPricingInterface"),
    ])?;
    let channel_pricing = context.item(&Value::from("channelPricing"))?;
    Ok(Value::from(!same(
        &channel_pricing.call("getPrice", &[])?,
        &channel_pricing.call("getMinimumPrice", &[])?,
    )))
}
