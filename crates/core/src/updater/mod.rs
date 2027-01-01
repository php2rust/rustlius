//! `sylius/sylius src/Sylius/Component/Core/Updater`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Updater

pub mod unpaid_orders_state_updater;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    unpaid_orders_state_updater::declare();
}
