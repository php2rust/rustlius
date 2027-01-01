//! `sylius/sylius src/Sylius/Component/Order/Modifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Modifier

pub mod order_item_quantity_modifier;
pub mod order_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_quantity_modifier::declare();
    order_modifier::declare();
}
