//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Doctrine/ORM

pub mod address_repository;
pub mod country_repository;
pub mod province_repository;
pub mod zone_member_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    address_repository::declare();
    country_repository::declare();
    province_repository::declare();
    zone_member_repository::declare();
}
