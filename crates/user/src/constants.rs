//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\User\Model\UserInterface",
        &[],
        &[("DEFAULT_ROLE", Value::from("ROLE_USER"))],
    );
    constants(
        r"Sylius\Component\User\Repository\UserRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
