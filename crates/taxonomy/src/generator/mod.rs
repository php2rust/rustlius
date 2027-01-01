//! `sylius/sylius src/Sylius/Component/Taxonomy/Generator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Generator

pub mod taxon_slug_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_slug_generator::declare();
}
