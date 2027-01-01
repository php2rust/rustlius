//! `sylius/sylius src/Sylius/Component/Core/Cart/Modifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Cart/Modifier

pub mod limiting_order_item_quantity_modifier;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    limiting_order_item_quantity_modifier::declare();
}
