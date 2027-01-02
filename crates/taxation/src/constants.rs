//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Taxation\Repository\TaxCategoryRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
