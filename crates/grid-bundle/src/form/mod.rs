//! `sylius/grid-bundle src/Bundle/Form`.
//!
//! Upstream: sylius/grid-bundle src/Bundle/Form

pub mod data_transformer;
pub mod registry;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_transformer::declare();
    registry::declare();
    type_::declare();
}
