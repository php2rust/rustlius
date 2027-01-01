//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
