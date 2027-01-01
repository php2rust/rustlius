//! `CatalogPromotionEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Checker/CatalogPromotionEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\CatalogPromotionEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\CatalogPromotionEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Core\Model\CatalogPromotionInterface"])
.property("private iterable $defaultCriteria")
.method("__construct(iterable $defaultCriteria = [])", constructor)
.method("isCatalogPromotionEligible(CatalogPromotionInterface $catalogPromotion): bool", is_catalog_promotion_eligible)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultCriteria", args[0].clone())?;
    Ok(Value::Null)
}

/// `isCatalogPromotionEligible()`.
fn is_catalog_promotion_eligible(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    for (_, criterion) in this.get("defaultCriteria")?.pairs()? {
        if !criterion.call("verify", &[catalog_promotion])?.is_truthy() {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}
