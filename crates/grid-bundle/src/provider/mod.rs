//! `sylius/grid-bundle src/Bundle/Provider`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Provider

pub mod service_grid_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    service_grid_provider::declare();
}
