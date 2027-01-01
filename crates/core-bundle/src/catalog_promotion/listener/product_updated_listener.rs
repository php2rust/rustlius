//! `ProductUpdatedListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Listener/ProductUpdatedListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Listener\ProductUpdatedListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Doctrine\ORM\EntityManagerInterface", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\ProductCatalogPromotionsProcessorInterface", r"Sylius\Component\Core\Event\ProductUpdated", r"Sylius\Component\Core\Repository\ProductRepositoryInterface"])
.property("private ProductRepositoryInterface $productRepository")
.property("private ProductCatalogPromotionsProcessorInterface $productCatalogPromotionsProcessor")
.property("private EntityManagerInterface $entityManager")
.method("__construct(\
                 ProductRepositoryInterface $productRepository, \
                 ProductCatalogPromotionsProcessorInterface $productCatalogPromotionsProcessor, \
                 EntityManagerInterface $entityManager)", constructor)
.method("__invoke(ProductUpdated $event): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productRepository", args[0].clone())?;
    this.set("productCatalogPromotionsProcessor", args[1].clone())?;
    this.set("entityManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = this.get("productRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => event.get("code")?])],
    )?;
    if product.is_null() {
        return Ok(Value::Null);
    }
    this.get("productCatalogPromotionsProcessor")?
        .call("process", &[&product])?;
    this.get("entityManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
