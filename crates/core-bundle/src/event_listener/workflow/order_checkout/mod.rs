//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderCheckout`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/Workflow/OrderCheckout

pub mod apply_create_transition_on_order_listener;
pub mod block_select_payment_from_payment_skipped_listener;
pub mod process_cart_listener;
pub mod resolve_order_checkout_state_listener;
pub mod resolve_order_payment_state_listener;
pub mod resolve_order_shipping_state_listener;
pub mod save_checkout_completion_date_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    apply_create_transition_on_order_listener::declare();
    block_select_payment_from_payment_skipped_listener::declare();
    process_cart_listener::declare();
    resolve_order_checkout_state_listener::declare();
    resolve_order_payment_state_listener::declare();
    resolve_order_shipping_state_listener::declare();
    save_checkout_completion_date_listener::declare();
}
