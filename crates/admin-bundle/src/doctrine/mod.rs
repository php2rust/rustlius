//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine

pub mod query;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    query::declare();
}
