//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Addressing\Model\Scope",
        &[],
        &[("ALL", Value::from("all"))],
    );
    constants(
        r"Sylius\Component\Addressing\Model\ZoneInterface",
        &[],
        &[
            ("TYPE_COUNTRY", Value::from("country")),
            ("TYPE_PROVINCE", Value::from("province")),
            ("TYPE_ZONE", Value::from("zone")),
        ],
    );
    constants(
        r"Sylius\Component\Addressing\Repository\AddressRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Addressing\Repository\CountryRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Addressing\Repository\ProvinceRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Addressing\Repository\ZoneMemberRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Addressing\Repository\ZoneRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
