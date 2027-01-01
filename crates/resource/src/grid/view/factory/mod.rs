//! `sylius/resource/Grid/View/Factory`.
//!
//! Upstream: sylius/resource/Grid/View/Factory

pub mod grid_view_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_view_factory::declare();
}
