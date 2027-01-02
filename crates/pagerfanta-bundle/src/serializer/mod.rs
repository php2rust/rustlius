//! `babdev/pagerfanta-bundle src/Serializer`.
//!
//! Upstream: babdev/pagerfanta-bundle src/Serializer

pub mod normalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    normalizer::declare();
}
