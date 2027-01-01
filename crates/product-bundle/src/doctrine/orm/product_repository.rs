//! `ProductRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Product\Repository\ProductRepositoryInterface"])
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
        .method(
            "findByNamePart(string $phrase, string $locale, ?int $limit = null): array",
            find_by_name_part,
        )
        .method(
            "findByPhrase(string $phrase, string $locale, ?int $limit = null): iterable",
            find_by_phrase,
        )
        .register();
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("andWhere", &[&Value::from("translation.name = :name")])?
        .call("setParameter", &[&Value::from("name"), name])?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByNamePart()`.
fn find_by_name_part(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let locale = &args[1];
    let limit = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call("andWhere", &[&Value::from("translation.name LIKE :name")])?
        .call(
            "setParameter",
            &[
                &Value::from("name"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setMaxResults", &[limit])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findByPhrase()`.
fn find_by_phrase(this: &Value, args: &[Value]) -> Outcome {
    let phrase = &args[0];
    let locale = &args[1];
    let limit = &args[2];
    let expr = this
        .call("getEntityManager", &[])?
        .call("getExpressionBuilder", &[])?;
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[
                &Value::from("o.translations"),
                &Value::from("translation"),
                &Value::from("WITH"),
                &Value::from("translation.locale = :locale"),
            ],
        )?
        .call(
            "andWhere",
            &[&expr.call(
                "orX",
                &[
                    &Value::from("translation.name LIKE :phrase"),
                    &Value::from("o.code LIKE :phrase"),
                ],
            )?],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("phrase"),
                &php::concat(&[&Value::from("%"), phrase, &Value::from("%")])?,
            ],
        )?
        .call("setParameter", &[&Value::from("locale"), locale])?
        .call("setMaxResults", &[limit])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}
