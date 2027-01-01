//! `EntityRepository`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Doctrine/ORM/EntityRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
        .uses(crate::doctrine::orm::resource_repository::resource_repository)
        .register();
}
