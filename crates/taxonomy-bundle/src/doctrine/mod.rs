//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
