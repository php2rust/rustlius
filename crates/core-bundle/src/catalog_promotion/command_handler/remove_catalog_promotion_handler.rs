//! `RemoveCatalogPromotionHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandHandler/RemoveCatalogPromotionHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\CommandHandler\RemoveCatalogPromotionHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Command\RemoveCatalogPromotion",
            r"Sylius\Component\Promotion\Repository\CatalogPromotionRepositoryInterface",
        ])
        .property("private CatalogPromotionRepositoryInterface $catalogPromotionRepository")
        .property("private EntityManagerInterface $entityManager")
        .method(
            "__construct(\
                 CatalogPromotionRepositoryInterface $catalogPromotionRepository, \
                 EntityManagerInterface $entityManager)",
            constructor,
        )
        .method("__invoke(RemoveCatalogPromotion $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionRepository", args[0].clone())?;
    this.set("entityManager", args[1].clone())?;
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
    if !same(
        &catalog_promotion.call("getState", &[])?,
        &Value::from("processing"),
    ) {
        return Err(php::exception(
            r"Sylius\Component\Promotion\Exception\InvalidCatalogPromotionStateException",
            &[&php::sprintf(&[
                &Value::from(
                    "Catalog promotion with code \"%s\" cannot be removed as it is not in a \
                 processing state.",
                ),
                &catalog_promotion.call("getCode", &[])?,
            ])?],
        )?);
    }
    this.get("entityManager")?
        .call("remove", &[&catalog_promotion])?;
    Ok(Value::Null)
}
