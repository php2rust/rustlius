//! `UpdateCatalogPromotionStateHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandHandler/UpdateCatalogPromotionStateHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandHandler\UpdateCatalogPromotionStateHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\UpdateCatalogPromotionState", r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionStateProcessorInterface", r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
.property("private CatalogPromotionStateProcessorInterface $catalogPromotionStateProcessor")
.property("private RepositoryInterface $catalogPromotionRepository")
.method("__construct(\
                 CatalogPromotionStateProcessorInterface $catalogPromotionStateProcessor, \
                 RepositoryInterface $catalogPromotionRepository)", constructor)
.method("__invoke(UpdateCatalogPromotionState $command): void", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionStateProcessor", args[0].clone())?;
    this.set("catalogPromotionRepository", args[1].clone())?;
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
    this.get("catalogPromotionStateProcessor")?
        .call("process", &[&catalog_promotion])?;
    Ok(Value::Null)
}
