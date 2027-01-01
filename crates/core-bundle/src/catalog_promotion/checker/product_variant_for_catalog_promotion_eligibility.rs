//! `ProductVariantForCatalogPromotionEligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Checker/ProductVariantForCatalogPromotionEligibility.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\ProductVariantForCatalogPromotionEligibility";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\ProductVariantForCatalogPromotionEligibilityInterface"])
.import(&[r"Sylius\Component\Core\Model\CatalogPromotionInterface", r"Sylius\Component\Core\Model\ProductVariantInterface", r"Symfony\Component\DependencyInjection\ServiceLocator"])
.property("private ServiceLocator $locator")
.method("__construct(ServiceLocator $locator)", constructor)
.method("isApplicableOnVariant(\
                 CatalogPromotionInterface $promotion, ProductVariantInterface $variant): bool", is_applicable_on_variant)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locator", args[0].clone())?;
    Ok(Value::Null)
}

/// `isApplicableOnVariant()`.
fn is_applicable_on_variant(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    let variant = &args[1];
    for (_, scope) in promotion.call("getScopes", &[])?.pairs()? {
        let checker = this
            .get("locator")?
            .call("get", &[&scope.call("getType", &[])?])?;
        if checker.call("inScope", &[&scope, variant])?.is_truthy() {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
