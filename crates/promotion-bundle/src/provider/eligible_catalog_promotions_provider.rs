//! `EligibleCatalogPromotionsProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Provider/EligibleCatalogPromotionsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Provider\EligibleCatalogPromotionsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\PromotionBundle\Provider\EligibleCatalogPromotionsProviderInterface",
        ])
        .import(&[r"Sylius\Component\Promotion\Repository\CatalogPromotionRepositoryInterface"])
        .property("private CatalogPromotionRepositoryInterface $catalogPromotionRepository")
        .property("private iterable $defaultCriteria")
        .method(
            "__construct(\
                 CatalogPromotionRepositoryInterface $catalogPromotionRepository, iterable \
                 $defaultCriteria = [])",
            constructor,
        )
        .method("provide(): array", provide)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionRepository", args[0].clone())?;
    this.set("defaultCriteria", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, _: &[Value]) -> Outcome {
    this.get("catalogPromotionRepository")?
        .call("findByCriteria", &[&this.get("defaultCriteria")?])
}
