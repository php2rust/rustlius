//! `sylius/grid-bundle src/Bundle/Grid`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Grid

pub mod abstract_grid;
pub mod invokable_grid;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_grid::declare();
    invokable_grid::declare();
}
