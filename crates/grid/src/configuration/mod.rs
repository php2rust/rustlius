//! `sylius/grid src/Component/Configuration`.
//!
//! Upstream: sylius/grid src/Component/Configuration

pub mod grid_configuration_extender;
pub mod grid_configuration_removals_handler;
pub mod grid_configuration_sorting_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_configuration_extender::declare();
    grid_configuration_removals_handler::declare();
    grid_configuration_sorting_handler::declare();
}
