//! `ProductAssociationTypeRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductAssociationTypeRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductAssociationTypeRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[
            r"Sylius\Component\Product\Repository\ProductAssociationTypeRepositoryInterface",
        ])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
        .method(
            "createListQueryBuilder(string $locale): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "findByName(string $name, string $locale): array",
            find_by_name,
        )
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
