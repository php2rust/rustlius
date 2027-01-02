//! `babdev/pagerfanta-bundle src/Serializer/Normalizer`.
//!
//! Upstream: babdev/pagerfanta-bundle src/Serializer/Normalizer

pub mod cursor_pager_normalizer;
pub mod pagerfanta_normalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cursor_pager_normalizer::declare();
    pagerfanta_normalizer::declare();
}
