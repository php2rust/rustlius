//! `ProductOptionRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductOptionRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductOptionRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Product\Repository\ProductOptionRepositoryInterface"])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
        .method(
            "createListQueryBuilder(string $locale): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method(
            "findByPhrase(\
                 string $phrase, string $locale, int $limit = 10, ?array $excludes = null): \
                 array",
            find_by_phrase,
        )
        .method("findByCodes(array $codes = []): array", find_by_codes)
        .register();
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("translation")])?
        .call(
            "leftJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.translations"), &Value::from("translation")],
        )?
        .call("andWhere", &[&Value::from("translation.name = :name")])?
        .call("andWhere", &[&Value::from("translation.locale = :locale")])?
        .call("setParameter", &[&Value::from("name"), name])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByPhrase()`.
fn find_by_phrase(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let limit = &args[2];
    let excludes = &args[3];
    let subquery_builder = this
        .call("createQueryBuilder", &[&Value::from("sq")])?
        .call(
            "innerJoin",
            &[
                &Value::from("sq.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.name LIKE :name"),
            ],
        )?
        .call("groupBy", &[&Value::from("sq.id")])?
        .call("addGroupBy", &[&Value::from("translation.translatable")])?
        .call(
            "orderBy",
            &[
                &Value::from("translation.translatable"),
                &Value::from("DESC"),
            ],
        )?;
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    if !excludes.is_null() {
        query_builder.call(
            "andWhere",
            &[&query_builder
                .call("expr", &[])?
                .call("notIn", &[&Value::from("o.code"), excludes])?],
        )?;
    }
    let results = query_builder
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "in",
                &[&Value::from("o"), &subquery_builder.call("getDQL", &[])?],
            )?],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("name"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("setMaxResults", &[limit])?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    for (_, result) in results.pairs()? {
        result.call(
            "setFallbackLocale",
            &[&php::array_key_first(&[&result
                .call("getTranslations", &[])?
                .call("toArray", &[])?])?],
        )?;
    }
    Ok(results)
}

/// `findByCodes()`.
fn find_by_codes(this: &Value, args: &[Value]) -> Outcome {
    let codes = &args[0];
    let expr = this
        .call("getEntityManager", &[])?
        .call("getExpressionBuilder", &[])?;
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "andWhere",
            &[&expr.call("in", &[&Value::from("o.code"), &Value::from(":codes")])?],
        )?
        .call("setParameter", &[&Value::from("codes"), codes])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}
