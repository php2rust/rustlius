//! `sylius/sylius src/Sylius/Bundle/OrderBundle/Form/DataMapper`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Form/DataMapper

pub mod order_item_quantity_data_mapper;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_quantity_data_mapper::declare();
}
