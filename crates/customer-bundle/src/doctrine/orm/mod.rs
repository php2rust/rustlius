//! `sylius/sylius src/Sylius/Bundle/CustomerBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Doctrine/ORM

pub mod customer_group_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    customer_group_repository::declare();
}
