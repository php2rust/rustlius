//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Form

pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    type_::declare();
}
