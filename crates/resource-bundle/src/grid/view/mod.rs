//! `sylius/resource-bundle src/Bundle/Grid/View`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Grid/View

pub mod legacy_grid_view_factory;
pub mod resource_grid_view;
pub mod resource_grid_view_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    legacy_grid_view_factory::declare();
    resource_grid_view::declare();
    resource_grid_view_factory::declare();
}
