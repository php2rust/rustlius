//! `sylius/sylius src/Sylius/Component/Taxonomy/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Factory

pub mod taxon_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    taxon_factory::declare();
}
