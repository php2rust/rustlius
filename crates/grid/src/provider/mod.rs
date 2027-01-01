//! `sylius/grid src/Component/Provider`.
//!
//! Upstream: sylius/grid src/Component/Provider

pub mod array_grid_provider;
pub mod chain_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    array_grid_provider::declare();
    chain_provider::declare();
}
