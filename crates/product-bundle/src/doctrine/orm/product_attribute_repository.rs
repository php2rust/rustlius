//! `ProductAttributeRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductAttributeRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductAttributeRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Product\Repository\ProductAttributeRepositoryInterface"])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
        .method(
            "createListQueryBuilder(string $locale): QueryBuilder",
            create_list_query_builder,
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
