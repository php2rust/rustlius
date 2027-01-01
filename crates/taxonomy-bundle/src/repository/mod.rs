//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Repository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Repository

pub mod taxon_tree_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_tree_repository::declare();
}
