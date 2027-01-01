//! `CatalogPromotionApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Applicator/CatalogPromotionApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Applicator\CatalogPromotionApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Applicator\CatalogPromotionApplicatorInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\CatalogPromotionEligibilityCheckerInterface", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\ProductVariantForCatalogPromotionEligibilityInterface", r"Sylius\Component\Core\Model\CatalogPromotionInterface", r"Sylius\Component\Core\Model\ProductVariantInterface", r"Sylius\Component\Promotion\Model\CatalogPromotionActionInterface"])
.property("private ActionBasedDiscountApplicatorInterface $actionBasedDiscountApplicator")
.property("private ProductVariantForCatalogPromotionEligibilityInterface $checker")
.property("private CatalogPromotionEligibilityCheckerInterface $catalogPromotionEligibilityChecker")
.method("__construct(\
                 ActionBasedDiscountApplicatorInterface $actionBasedDiscountApplicator, \
                 ProductVariantForCatalogPromotionEligibilityInterface $checker, \
                 CatalogPromotionEligibilityCheckerInterface \
                 $catalogPromotionEligibilityChecker)", constructor)
.method("applyOnVariant(\
                 ProductVariantInterface $variant, CatalogPromotionInterface \
                 $catalogPromotion): void", apply_on_variant)
.method("private applyDiscountFromAction(\
                 CatalogPromotionInterface $catalogPromotion, CatalogPromotionActionInterface \
                 $action, ProductVariantInterface $variant): void", apply_discount_from_action)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("actionBasedDiscountApplicator", args[0].clone())?;
    this.set("checker", args[1].clone())?;
    this.set("catalogPromotionEligibilityChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `applyOnVariant()`.
fn apply_on_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let catalog_promotion = &args[1];
    if !this
        .get("catalogPromotionEligibilityChecker")?
        .call("isCatalogPromotionEligible", &[catalog_promotion])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    if !this
        .get("checker")?
        .call("isApplicableOnVariant", &[catalog_promotion, variant])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    for (_, action) in catalog_promotion.call("getActions", &[])?.pairs()? {
        this.call(
            "applyDiscountFromAction",
            &[catalog_promotion, &action, variant],
        )?;
    }
    Ok(Value::Null)
}

/// `applyDiscountFromAction()`.
fn apply_discount_from_action(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    let action = &args[1];
    let variant = &args[2];
    for (_, channel) in catalog_promotion.call("getChannels", &[])?.pairs()? {
        let channel_pricing = variant.call("getChannelPricingForChannel", &[&channel])?;
        if channel_pricing.is_null() {
            continue;
        }
        this.get("actionBasedDiscountApplicator")?.call(
            "applyDiscountOnChannelPricing",
            &[catalog_promotion, action, &channel_pricing],
        )?;
    }
    Ok(Value::Null)
}
