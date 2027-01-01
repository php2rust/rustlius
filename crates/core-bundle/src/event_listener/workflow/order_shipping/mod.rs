//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderShipping`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderShipping

pub mod resolve_order_state_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resolve_order_state_listener::declare();
}
