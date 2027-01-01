//! `sylius/grid src/Component/Builder`.
//!
//! Upstream: sylius/grid src/Component/Builder

pub mod action_group;
pub mod grid_builder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action_group::declare();
    grid_builder::declare();
}
