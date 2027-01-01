//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow

pub mod order;
pub mod order_checkout;
pub mod order_payment;
pub mod order_shipping;
pub mod payment;
pub mod shipment;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order::declare();
    order_checkout::declare();
    order_payment::declare();
    order_shipping::declare();
    payment::declare();
    shipment::declare();
}
