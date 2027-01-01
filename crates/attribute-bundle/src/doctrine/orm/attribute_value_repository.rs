//! `AttributeValueRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine/ORM/AttributeValueRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Doctrine\ORM\AttributeValueRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Attribute\Repository\AttributeValueRepositoryInterface"])
        .register();
}
