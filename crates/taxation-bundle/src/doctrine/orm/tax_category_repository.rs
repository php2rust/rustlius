//! `TaxCategoryRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxationBundle/Doctrine/ORM/TaxCategoryRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\TaxationBundle\Doctrine\ORM\TaxCategoryRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Taxation\Repository\TaxCategoryRepositoryInterface"])
        .method("findByName(string $name): array", find_by_name)
        .register();
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call(
        "findBy",
        &[&Value::from(php_array!["name" => name.clone()])],
    )
}
