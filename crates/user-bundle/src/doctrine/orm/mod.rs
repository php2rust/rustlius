//! `sylius/sylius src/Sylius/Bundle/UserBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Doctrine/ORM

pub mod user_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user_repository::declare();
}
