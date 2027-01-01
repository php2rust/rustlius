//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Shipment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Shipment

pub mod assign_shipping_date_listener;
pub mod resolve_order_shipment_state_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    assign_shipping_date_listener::declare();
    resolve_order_shipment_state_listener::declare();
}
