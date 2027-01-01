//! `sylius/resource/Twig`.
//!
//! Upstream: sylius/resource/Twig

pub mod context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
}
