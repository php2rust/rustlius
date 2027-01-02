//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Grid/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Grid/Provider

pub mod override_grid_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    override_grid_provider::declare();
}
