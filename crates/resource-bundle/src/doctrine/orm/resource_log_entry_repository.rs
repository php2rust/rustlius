//! `ResourceLogEntryRepository`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Doctrine/ORM/ResourceLogEntryRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\ResourceLogEntryRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[
            r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\ResourceLogEntryRepositoryInterface",
        ])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
        .method(
            "createByObjectIdQueryBuilder(string $objectId): QueryBuilder",
            create_by_object_id_query_builder,
        )
        .register();
}

/// `createByObjectIdQueryBuilder()`.
fn create_by_object_id_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let object_id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("log")])?
        .call("where", &[&Value::from("log.objectId = :objectId")])?
        .call("setParameter", &[&Value::from("objectId"), object_id])
}
