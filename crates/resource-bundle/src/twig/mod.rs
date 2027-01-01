//! `sylius/resource-bundle src/Bundle/Twig`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Twig

pub mod context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    context::declare();
}
