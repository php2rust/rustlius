//! `sylius/sylius src/Sylius/Bundle/InventoryBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/InventoryBundle/Validator/Constraints

pub mod in_stock;
pub mod in_stock_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    in_stock::declare();
    in_stock_validator::declare();
}
