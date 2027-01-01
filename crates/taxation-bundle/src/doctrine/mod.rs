//! `sylius/sylius src/Sylius/Bundle/TaxationBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxationBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
