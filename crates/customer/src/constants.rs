//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Customer\Model\CustomerInterface",
        &[],
        &[
            ("UNKNOWN_GENDER", Value::from("u")),
            ("MALE_GENDER", Value::from("m")),
            ("FEMALE_GENDER", Value::from("f")),
        ],
    );
    constants(
        r"Sylius\Component\Customer\Repository\CustomerGroupRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
