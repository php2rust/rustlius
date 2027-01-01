//! `sylius/twig-hooks src/Registry`.
//!
//! Upstream: sylius/twig-hooks src/Registry

pub mod hookables_registry;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    hookables_registry::declare();
}
