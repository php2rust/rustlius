//! `sylius/grid-bundle src/Bundle/Config`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Config

pub mod grid_config;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_config::declare();
}
