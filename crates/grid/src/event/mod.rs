//! `sylius/grid src/Component/Event`.
//!
//! Upstream: sylius/grid src/Component/Event

pub mod grid_definition_converter_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_definition_converter_event::declare();
}
