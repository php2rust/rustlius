//! `sylius/sylius src/Sylius/Component/Core/Inventory/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory/Checker

pub mod order_item_availability_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_availability_checker::declare();
}
