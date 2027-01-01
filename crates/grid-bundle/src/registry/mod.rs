//! `sylius/grid-bundle src/Bundle/Registry`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Registry

pub mod grid_registry;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_registry::declare();
}
