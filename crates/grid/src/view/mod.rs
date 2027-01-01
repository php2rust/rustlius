//! `sylius/grid src/Component/View`.
//!
//! Upstream: sylius/grid src/Component/View

pub mod grid_view;
pub mod grid_view_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_view::declare();
    grid_view_factory::declare();
}
