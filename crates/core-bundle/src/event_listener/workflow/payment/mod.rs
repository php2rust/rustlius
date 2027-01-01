//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Payment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Payment

pub mod process_order_listener;
pub mod resolve_order_payment_state_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    process_order_listener::declare();
    resolve_order_payment_state_listener::declare();
}
