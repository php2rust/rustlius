//! `ProductVariantCreatedListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Listener/ProductVariantCreatedListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Listener\ProductVariantCreatedListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Doctrine\ORM\EntityManagerInterface", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\ProductVariantCatalogPromotionsProcessorInterface", r"Sylius\Component\Core\Event\ProductVariantCreated", r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface"])
.property("private ProductVariantRepositoryInterface $productVariantRepository")
.property("private ProductVariantCatalogPromotionsProcessorInterface $productVariantCatalogPromotionsProcessor")
.property("private EntityManagerInterface $entityManager")
.method("__construct(\
                 ProductVariantRepositoryInterface $productVariantRepository, \
                 ProductVariantCatalogPromotionsProcessorInterface \
                 $productVariantCatalogPromotionsProcessor, EntityManagerInterface \
                 $entityManager)", constructor)
.method("__invoke(ProductVariantCreated $event): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantRepository", args[0].clone())?;
    this.set("productVariantCatalogPromotionsProcessor", args[1].clone())?;
    this.set("entityManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let variant = this.get("productVariantRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => event.get("code")?])],
    )?;
    if variant.is_null() {
        return Ok(Value::Null);
    }
    this.get("productVariantCatalogPromotionsProcessor")?
        .call("process", &[&variant])?;
    this.get("entityManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
