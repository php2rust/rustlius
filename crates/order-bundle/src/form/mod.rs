//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Form`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Form

pub mod data_mapper;
pub mod type_;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    data_mapper::declare();
    type_::declare();
}
