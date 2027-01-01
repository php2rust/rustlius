//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/Order

pub mod assign_order_number_listener;
pub mod assign_order_token_listener;
pub mod cancel_order_payment_listener;
pub mod cancel_order_shipping_listener;
pub mod cancel_payment_listener;
pub mod cancel_shipment_listener;
pub mod create_payment_listener;
pub mod create_shipment_listener;
pub mod decrement_promotion_usages_listener;
pub mod give_back_inventory_listener;
pub mod hold_inventory_listener;
pub mod increment_promotion_usages_listener;
pub mod remove_unused_promotion_coupon_listener;
pub mod request_order_payment_listener;
pub mod request_order_shipping_listener;
pub mod save_customer_addresses_listener;
pub mod set_immutable_names_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    assign_order_number_listener::declare();
    assign_order_token_listener::declare();
    cancel_order_payment_listener::declare();
    cancel_order_shipping_listener::declare();
    cancel_payment_listener::declare();
    cancel_shipment_listener::declare();
    create_payment_listener::declare();
    create_shipment_listener::declare();
    decrement_promotion_usages_listener::declare();
    give_back_inventory_listener::declare();
    hold_inventory_listener::declare();
    increment_promotion_usages_listener::declare();
    remove_unused_promotion_coupon_listener::declare();
    request_order_payment_listener::declare();
    request_order_shipping_listener::declare();
    save_customer_addresses_listener::declare();
    set_immutable_names_listener::declare();
}
