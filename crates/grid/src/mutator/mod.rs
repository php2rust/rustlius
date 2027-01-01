//! `sylius/grid src/Component/Mutator`.
//!
//! Upstream: sylius/grid src/Component/Mutator

pub mod grid_mutator_collection;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    grid_mutator_collection::declare();
}
