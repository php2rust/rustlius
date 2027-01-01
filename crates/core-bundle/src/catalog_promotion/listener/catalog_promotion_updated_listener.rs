//! `CatalogPromotionUpdatedListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Listener/CatalogPromotionUpdatedListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Listener\CatalogPromotionUpdatedListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Doctrine\ORM\EntityManagerInterface", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\AllProductVariantsCatalogPromotionsProcessorInterface", r"Sylius\Component\Promotion\Event\CatalogPromotionUpdated", r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface", r"Symfony\Component\Messenger\MessageBusInterface"])
.property("private AllProductVariantsCatalogPromotionsProcessorInterface $allProductVariantsCatalogPromotionsProcessor")
.property("private RepositoryInterface $catalogPromotionRepository")
.property("private EntityManagerInterface $entityManager")
.property("private MessageBusInterface $messageBus")
.method("__construct(\
                 AllProductVariantsCatalogPromotionsProcessorInterface \
                 $allProductVariantsCatalogPromotionsProcessor, RepositoryInterface \
                 $catalogPromotionRepository, EntityManagerInterface $entityManager, \
                 MessageBusInterface $messageBus)", constructor)
.method("__invoke(CatalogPromotionUpdated $event): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set(
        "allProductVariantsCatalogPromotionsProcessor",
        args[0].clone(),
    )?;
    this.set("catalogPromotionRepository", args[1].clone())?;
    this.set("entityManager", args[2].clone())?;
    this.set("messageBus", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let catalog_promotion = this.get("catalogPromotionRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => event.get("code")?])],
    )?;
    if catalog_promotion.is_null() {
        return Ok(Value::Null);
    }
    this.get("messageBus")?.call(
        "dispatch",
        &[&construct(
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\UpdateCatalogPromotionState",
            &[&catalog_promotion.call("getCode", &[])?],
        )?],
    )?;
    this.get("allProductVariantsCatalogPromotionsProcessor")?
        .call("process", &[])?;
    this.get("entityManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
