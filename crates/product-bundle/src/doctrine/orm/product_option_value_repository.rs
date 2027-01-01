//! `ProductOptionValueRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine/ORM/ProductOptionValueRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductOptionValueRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Product\Repository\ProductOptionValueRepositoryInterface"])
        .register();
}
