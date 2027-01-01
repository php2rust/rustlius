//! `sylius/grid-bundle src/Bundle/Twig`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Twig

pub mod bulk_action_grid_extension;
pub mod grid_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    bulk_action_grid_extension::declare();
    grid_extension::declare();
}
