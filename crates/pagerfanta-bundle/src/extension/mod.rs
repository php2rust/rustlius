//! `pagerfanta/pagerfanta lib/Twig/Extension`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Twig/Extension

pub mod pagerfanta_extension;
pub mod pagerfanta_runtime;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    pagerfanta_extension::declare();
    pagerfanta_runtime::declare();
}
