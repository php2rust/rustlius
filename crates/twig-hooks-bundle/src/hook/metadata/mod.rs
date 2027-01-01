//! `sylius/twig-hooks src/Hook/Metadata`.
//!
//! Upstream: sylius/twig-hooks src/Hook/Metadata

pub mod hook_metadata;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hook_metadata::declare();
}
