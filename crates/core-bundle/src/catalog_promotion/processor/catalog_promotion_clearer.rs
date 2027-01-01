//! `CatalogPromotionClearer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor/CatalogPromotionClearer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionClearer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionClearerInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelPricingInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
        ])
        .method(
            "clearVariant(ProductVariantInterface $variant): void",
            clear_variant,
        )
        .method(
            "private clearChannelPricing(ChannelPricingInterface $channelPricing): void",
            clear_channel_pricing,
        )
        .register();
}

/// `clearVariant()`.
fn clear_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    for (_, channel_pricing) in variant.call("getChannelPricings", &[])?.pairs()? {
        this.call("clearChannelPricing", &[&channel_pricing])?;
    }
    Ok(Value::Null)
}

/// `clearChannelPricing()`.
fn clear_channel_pricing(_: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    if channel_pricing
        .call("getAppliedPromotions", &[])?
        .call("isEmpty", &[])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    if !channel_pricing.call("getOriginalPrice", &[])?.is_null() {
        channel_pricing.call(
            "setPrice",
            &[&channel_pricing.call("getOriginalPrice", &[])?],
        )?;
    }
    channel_pricing.call("clearAppliedPromotions", &[])?;
    Ok(Value::Null)
}
