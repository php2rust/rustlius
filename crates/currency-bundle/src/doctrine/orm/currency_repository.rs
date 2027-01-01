//! `CurrencyRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Doctrine/ORM/CurrencyRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CurrencyBundle\Doctrine\ORM\CurrencyRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Currency\Repository\CurrencyRepositoryInterface"])
        .register();
}
