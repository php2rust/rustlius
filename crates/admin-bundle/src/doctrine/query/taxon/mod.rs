//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine/Query/Taxon`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Doctrine/Query/Taxon

pub mod all_taxons;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    all_taxons::declare();
}
