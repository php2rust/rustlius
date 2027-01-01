//! `sylius/grid src/Component/Attribute`.
//!
//! Upstream: sylius/grid src/Component/Attribute

pub mod as_field;
pub mod as_filter;
pub mod as_grid_mutator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    as_field::declare();
    as_filter::declare();
    as_grid_mutator::declare();
}
