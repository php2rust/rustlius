//! `Enabled`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Criteria/Enabled.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Criteria\Enabled";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PromotionBundle\Criteria\CriteriaInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Promotion\Model\CatalogPromotionInterface",
        ])
        .method(
            "filterQueryBuilder(QueryBuilder $queryBuilder): QueryBuilder",
            filter_query_builder,
        )
        .method(
            "verify(CatalogPromotionInterface $catalogPromotion): bool",
            verify,
        )
        .register();
}

/// `filterQueryBuilder()`.
fn filter_query_builder(_: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    let root = query_builder
        .call("getRootAliases", &[])?
        .item(&Value::from(0))?;
    query_builder
        .call(
            "andWhere",
            &[&php::concat(&[&root, &Value::from(".enabled = :enabled")])?],
        )?
        .call(
            "setParameter",
            &[&Value::from("enabled"), &Value::from(true)],
        )?;
    Ok(query_builder.clone())
}

/// `verify()`.
fn verify(_: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    catalog_promotion.call("isEnabled", &[])
}
