//! `sylius/sylius src/Sylius/Bundle/CustomerBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
