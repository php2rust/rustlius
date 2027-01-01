//! `DateRange`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Criteria/DateRange.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Criteria\DateRange";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PromotionBundle\Criteria\CriteriaInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Promotion\Model\CatalogPromotionInterface",
            r"Symfony\Component\Clock\ClockInterface",
        ])
        .property("private ClockInterface $clock")
        .method("__construct(ClockInterface $clock)", constructor)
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

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("clock", args[0].clone())?;
    Ok(Value::Null)
}

/// `filterQueryBuilder()`.
fn filter_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    let root = query_builder
        .call("getRootAliases", &[])?
        .item(&Value::from(0))?;
    query_builder
        .call(
            "andWhere",
            &[&php::sprintf(&[
                &Value::from("%s.startDate IS NULL OR %s.startDate <= :date"),
                &root,
                &root,
            ])?],
        )?
        .call(
            "andWhere",
            &[&php::sprintf(&[
                &Value::from("%s.endDate IS NULL OR %s.endDate > :date"),
                &root,
                &root,
            ])?],
        )?
        .call(
            "setParameter",
            &[&Value::from("date"), &this.get("clock")?.call("now", &[])?],
        )?;
    Ok(query_builder.clone())
}

/// `verify()`.
fn verify(this: &Value, args: &[Value]) -> Outcome {
    let catalog_promotion = &args[0];
    let now = this.get("clock")?.call("now", &[])?;
    Ok(Value::from(
        (catalog_promotion.call("getStartDate", &[])?.is_null()
            || !ops::less(&now, &catalog_promotion.call("getStartDate", &[])?))
            && (catalog_promotion.call("getEndDate", &[])?.is_null()
                || ops::less(&now, &catalog_promotion.call("getEndDate", &[])?)),
    ))
}
