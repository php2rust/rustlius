//! `DisableCatalogPromotionHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandHandler/DisableCatalogPromotionHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandHandler\DisableCatalogPromotionHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\DisableCatalogPromotion", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\AllProductVariantsCatalogPromotionsProcessorInterface", r"Sylius\Component\Promotion\Repository\CatalogPromotionRepositoryInterface"])
.property("private CatalogPromotionRepositoryInterface $catalogPromotionRepository")
.property("private AllProductVariantsCatalogPromotionsProcessorInterface $allProductVariantsCatalogPromotionsProcessor")
.method("__construct(\
                 CatalogPromotionRepositoryInterface $catalogPromotionRepository, \
                 AllProductVariantsCatalogPromotionsProcessorInterface \
                 $allProductVariantsCatalogPromotionsProcessor)", constructor)
.method("__invoke(DisableCatalogPromotion $command): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionRepository", args[0].clone())?;
    this.set(
        "allProductVariantsCatalogPromotionsProcessor",
        args[1].clone(),
    )?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let catalog_promotion = this.get("catalogPromotionRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => command.get("code")?])],
    )?;
    if catalog_promotion.is_null() {
        return Ok(Value::Null);
    }
    catalog_promotion.call("disable", &[])?;
    this.get("allProductVariantsCatalogPromotionsProcessor")?
        .call("process", &[])?;
    Ok(Value::Null)
}
