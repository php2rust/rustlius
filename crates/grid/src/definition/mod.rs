//! `sylius/grid src/Component/Definition`.
//!
//! Upstream: sylius/grid src/Component/Definition

pub mod action;
pub mod action_group;
pub mod array_to_definition_converter;
pub mod field;
pub mod filter;
pub mod grid;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    action_group::declare();
    array_to_definition_converter::declare();
    field::declare();
    filter::declare();
    grid::declare();
}
