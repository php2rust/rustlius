//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Currency\Repository\CurrencyRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Currency\Repository\ExchangeRateRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
