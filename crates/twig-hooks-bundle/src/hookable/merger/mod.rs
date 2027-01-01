//! `sylius/twig-hooks src/Hookable/Merger`.
//!
//! Upstream: sylius/twig-hooks src/Hookable/Merger

pub mod hookable_merger;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hookable_merger::declare();
}
