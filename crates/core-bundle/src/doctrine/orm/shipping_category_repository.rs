//! `ShippingCategoryRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ShippingCategoryRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ShippingCategoryRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ShippingCategoryRepositoryInterface"])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
        .method(
            "createListQueryBuilder(): QueryBuilder",
            create_list_query_builder,
        )
        .register();
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])
}
