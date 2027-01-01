//! `sylius/grid-bundle src/Bundle/Templating/Helper`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Templating/Helper

pub mod bulk_action_grid_helper;
pub mod grid_helper;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    bulk_action_grid_helper::declare();
    grid_helper::declare();
}
