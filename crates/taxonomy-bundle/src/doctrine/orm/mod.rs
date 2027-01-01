//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Doctrine/ORM

pub mod taxon_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_repository::declare();
}
