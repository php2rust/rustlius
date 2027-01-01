//! `sylius/sylius src/Sylius/Component/Core/Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Order

pub mod order_item_names_setter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_item_names_setter::declare();
}
