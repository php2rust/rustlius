//! `sylius/sylius src/Sylius/Component/Inventory/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Inventory/Checker

pub mod availability_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    availability_checker::declare();
}
