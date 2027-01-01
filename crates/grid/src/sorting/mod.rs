//! `sylius/grid src/Component/Sorting`.
//!
//! Upstream: sylius/grid src/Component/Sorting

pub mod sorter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    sorter::declare();
}
