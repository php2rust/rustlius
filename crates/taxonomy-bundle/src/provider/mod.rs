//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Provider

pub mod taxon_tree_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_tree_provider::declare();
}
