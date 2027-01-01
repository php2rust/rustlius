//! `sylius/sylius src/Sylius/Component/Core/Inventory/Operator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory/Operator

pub mod order_inventory_operator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_inventory_operator::declare();
}
