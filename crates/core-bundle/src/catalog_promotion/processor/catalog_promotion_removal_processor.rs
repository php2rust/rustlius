//! `CatalogPromotionRemovalProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor/CatalogPromotionRemovalProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionRemovalProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionRemovalProcessorInterface"])
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Announcer\CatalogPromotionRemovalAnnouncerInterface", r"Sylius\Component\Core\Model\CatalogPromotionInterface", r"Sylius\Component\Promotion\Repository\CatalogPromotionRepositoryInterface"])
.property("private CatalogPromotionRepositoryInterface $catalogPromotionRepository")
.property("private CatalogPromotionRemovalAnnouncerInterface $catalogPromotionRemovalAnnouncer")
.method("__construct(\
                 CatalogPromotionRepositoryInterface $catalogPromotionRepository, \
                 CatalogPromotionRemovalAnnouncerInterface $catalogPromotionRemovalAnnouncer)", constructor)
.method("removeCatalogPromotion(string $catalogPromotionCode): void", remove_catalog_promotion)
.method("private getCatalogPromotion(string $catalogPromotionCode): CatalogPromotionInterface", get_catalog_promotion)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionRepository", args[0].clone())?;
    this.set("catalogPromotionRemovalAnnouncer", args[1].clone())?;
    Ok(Value::Null)
}

/// `removeCatalogPromotion()`.
fn remove_catalog_promotion(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion_code = &args[0];
    let catalog_promotion = this.call("getCatalogPromotion", &[catalog_promotion_code])?;
    if same(
        &catalog_promotion.call("getState", &[])?,
        &Value::from("processing"),
    ) {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\InvalidCatalogPromotionStateException",
            &[&php::sprintf(&[
                &Value::from(
                    "Catalog promotion with code \"%s\" cannot be removed as it is now being \
                 processed.",
                ),
                catalog_promotion_code,
            ])?],
        )?);
    }
    if !php::in_array(&[
        &catalog_promotion.call("getState", &[])?,
        &Value::from(php_array!["active", "inactive"]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Err(php::exception(
            "DomainException",
            &[&Value::from("Invalid catalog promotion state.")],
        )?);
    }
    this.get("catalogPromotionRemovalAnnouncer")?
        .call("dispatchCatalogPromotionRemoval", &[&catalog_promotion])?;
    Ok(Value::Null)
}

/// `getCatalogPromotion()`.
fn get_catalog_promotion(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion_code = &args[0];
    let catalog_promotion = this.get("catalogPromotionRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => catalog_promotion_code.clone()],
        )],
    )?;
    if catalog_promotion.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\CatalogPromotionNotFoundException",
            &[&Value::from(
                "Catalog promotion with given code does not exist.",
            )],
        )?);
    }
    Ok(catalog_promotion)
}
