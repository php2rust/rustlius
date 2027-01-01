//! `sylius/sylius src/Sylius/Component/Core/Inventory/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Inventory/Exception

pub mod not_enough_units_on_hand_exception;
pub mod not_enough_units_on_hold_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    not_enough_units_on_hand_exception::declare();
    not_enough_units_on_hold_exception::declare();
}
