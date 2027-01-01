//! `sylius/twig-hooks src/Hookable/Metadata`.
//!
//! Upstream: sylius/twig-hooks src/Hookable/Metadata

pub mod hookable_metadata;
pub mod hookable_metadata_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hookable_metadata::declare();
    hookable_metadata_factory::declare();
}
