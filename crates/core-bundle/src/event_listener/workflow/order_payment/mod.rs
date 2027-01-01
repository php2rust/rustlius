//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderPayment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderPayment

pub mod resolve_order_state_listener;
pub mod sell_order_inventory_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resolve_order_state_listener::declare();
    sell_order_inventory_listener::declare();
}
