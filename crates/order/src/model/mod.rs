//! The models.

pub mod adjustment;
pub mod order;
pub mod order_item;
pub mod order_item_unit;
pub mod order_sequence;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    adjustment::declare();
    order::declare();
    order_item::declare();
    order_item_unit::declare();
    order_sequence::declare();
}
