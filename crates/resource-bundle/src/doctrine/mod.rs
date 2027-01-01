//! `sylius/resource-bundle src/Bundle/Doctrine`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
