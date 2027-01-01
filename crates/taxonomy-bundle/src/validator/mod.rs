//! `sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Validator

pub mod constraints;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
}
