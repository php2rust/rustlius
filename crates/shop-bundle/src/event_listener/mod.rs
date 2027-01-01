//! `sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener

pub mod cart_item_add_listener;
pub mod cart_item_remove_listener;
pub mod customer_email_updater_listener;
pub mod non_channel_locale_listener;
pub mod order_complete_listener;
pub mod order_customer_ip_listener;
pub mod order_integrity_checker;
pub mod order_locale_assigner;
pub mod session_cart_subscriber;
pub mod shop_cart_blamer_listener;
pub mod shop_customer_account_sub_section_cache_control_subscriber;
pub mod shop_user_logout_handler;
pub mod user_cart_recalculation_listener;
pub mod user_impersonated_listener;
pub mod user_registration_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cart_item_add_listener::declare();
    cart_item_remove_listener::declare();
    customer_email_updater_listener::declare();
    non_channel_locale_listener::declare();
    order_complete_listener::declare();
    order_customer_ip_listener::declare();
    order_integrity_checker::declare();
    order_locale_assigner::declare();
    session_cart_subscriber::declare();
    shop_cart_blamer_listener::declare();
    shop_customer_account_sub_section_cache_control_subscriber::declare();
    shop_user_logout_handler::declare();
    user_cart_recalculation_listener::declare();
    user_impersonated_listener::declare();
    user_registration_listener::declare();
}
