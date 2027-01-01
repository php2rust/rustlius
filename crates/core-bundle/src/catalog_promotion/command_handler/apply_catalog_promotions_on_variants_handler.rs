//! `ApplyCatalogPromotionsOnVariantsHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandHandler/ApplyCatalogPromotionsOnVariantsHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandHandler\ApplyCatalogPromotionsOnVariantsHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Applicator\CatalogPromotionApplicatorInterface", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\ApplyCatalogPromotionsOnVariants", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionClearerInterface", r"Sylius\Bundle\PromotionBundle\Provider\EligibleCatalogPromotionsProviderInterface", r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface"])
.property("private EligibleCatalogPromotionsProviderInterface $catalogPromotionsProvider")
.property("private CatalogPromotionApplicatorInterface $catalogPromotionApplicator")
.property("private ProductVariantRepositoryInterface $productVariantRepository")
.property("private CatalogPromotionClearerInterface $clearer")
.method("__construct(\
                 EligibleCatalogPromotionsProviderInterface $catalogPromotionsProvider, \
                 CatalogPromotionApplicatorInterface $catalogPromotionApplicator, \
                 ProductVariantRepositoryInterface $productVariantRepository, \
                 CatalogPromotionClearerInterface $clearer)", constructor)
.method("__invoke(ApplyCatalogPromotionsOnVariants $updateVariants): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionsProvider", args[0].clone())?;
    this.set("catalogPromotionApplicator", args[1].clone())?;
    this.set("productVariantRepository", args[2].clone())?;
    this.set("clearer", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let update_variants = &args[0];
    let catalog_promotions = this
        .get("catalogPromotionsProvider")?
        .call("provide", &[])?;
    let variants = this
        .get("productVariantRepository")?
        .call("findByCodes", &[&update_variants.get("variantsCodes")?])?;
    for (_, variant) in variants.pairs()? {
        assert::is_instance_of(&[
            &variant,
            &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
        ])?;
        this.get("clearer")?.call("clearVariant", &[&variant])?;
        for (_, promotion) in catalog_promotions.pairs()? {
            this.get("catalogPromotionApplicator")?
                .call("applyOnVariant", &[&variant, &promotion])?;
        }
    }
    Ok(Value::Null)
}
