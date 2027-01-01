//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Checkout

pub mod choose_payment_method_handler;
pub mod choose_shipping_method_handler;
pub mod complete_order_handler;
pub mod exception;
pub mod send_order_confirmation_handler;
pub mod send_shipment_confirmation_email_handler;
pub mod ship_shipment_handler;
pub mod update_cart_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    choose_payment_method_handler::declare();
    choose_shipping_method_handler::declare();
    complete_order_handler::declare();
    exception::declare();
    send_order_confirmation_handler::declare();
    send_shipment_confirmation_email_handler::declare();
    ship_shipment_handler::declare();
    update_cart_handler::declare();
}
