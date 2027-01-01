//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Checkout

pub mod choose_payment_method;
pub mod choose_shipping_method;
pub mod complete_order;
pub mod send_order_confirmation;
pub mod send_shipment_confirmation_email;
pub mod ship_shipment;
pub mod update_cart;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    choose_payment_method::declare();
    choose_shipping_method::declare();
    complete_order::declare();
    send_order_confirmation::declare();
    send_shipment_confirmation_email::declare();
    ship_shipment::declare();
    update_cart::declare();
}
