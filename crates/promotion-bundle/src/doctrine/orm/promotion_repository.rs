//! `PromotionRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine/ORM/PromotionRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Doctrine\ORM\PromotionRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Promotion\Repository\PromotionRepositoryInterface"])
        .import(&["DateTimeInterface", r"Doctrine\ORM\QueryBuilder"])
        .method("findActive(): array", find_active)
        .method("findByName(string $name): array", find_by_name)
        .method(
            "protected filterByActive(\
                 QueryBuilder $queryBuilder, ?DateTimeInterface $date = null): QueryBuilder",
            filter_by_active,
        )
        .register();
}

/// `findActive()`.
fn find_active(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "filterByActive",
        &[&this.call("createQueryBuilder", &[&Value::from("o")])?],
    )?
    .call(
        "addOrderBy",
        &[&Value::from("o.priority"), &Value::from("desc")],
    )?
    .call("getQuery", &[])?
    .call("getResult", &[])
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call(
        "findBy",
        &[&Value::from(php_array!["name" => name.clone()])],
    )
}

/// `filterByActive()`.
fn filter_by_active(_: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    let date = &args[1];
    query_builder
        .call(
            "andWhere",
            &[&Value::from("o.startsAt IS NULL OR o.startsAt < :date")],
        )?
        .call(
            "andWhere",
            &[&Value::from("o.endsAt IS NULL OR o.endsAt > :date")],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("date"),
                &match date.clone() {
                    value if value.is_truthy() => value,
                    _ => construct("DateTime", &[])?,
                },
            ],
        )
}
