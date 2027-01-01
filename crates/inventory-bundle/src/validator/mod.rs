//! `sylius/sylius src/Sylius/Bundle/InventoryBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/InventoryBundle/Validator

pub mod constraints;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
}
