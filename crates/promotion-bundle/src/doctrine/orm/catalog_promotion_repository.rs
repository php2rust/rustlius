//! `CatalogPromotionRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine/ORM/CatalogPromotionRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Doctrine\ORM\CatalogPromotionRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Promotion\Repository\CatalogPromotionRepositoryInterface"])
        .method(
            "findByCriteria(iterable $criteria): array",
            find_by_criteria,
        )
        .register();
}

/// `findByCriteria()`.
fn find_by_criteria(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    for (_, criterion) in criteria.pairs()? {
        criterion.call("filterQueryBuilder", &[&query_builder])?;
    }
    query_builder
        .call("addSelect", &[&Value::from("scopes")])?
        .call("addSelect", &[&Value::from("actions")])?
        .call(
            "leftJoin",
            &[&Value::from("o.scopes"), &Value::from("scopes")],
        )?
        .call(
            "leftJoin",
            &[&Value::from("o.actions"), &Value::from("actions")],
        )?
        .call(
            "orderBy",
            &[&Value::from("o.exclusive"), &Value::from("desc")],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("o.priority"), &Value::from("desc")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}
