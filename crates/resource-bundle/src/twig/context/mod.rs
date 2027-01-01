//! `sylius/resource-bundle src/Bundle/Twig/Context`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Twig/Context

pub mod legacy_context_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    legacy_context_factory::declare();
}
