//! `sylius/sylius src/Sylius/Bundle/ApiBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventListener

pub mod admin_authentication_success_listener;
pub mod api_cart_blamer_listener;
pub mod authentication_success_listener;
pub mod jwt_audience_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_authentication_success_listener::declare();
    api_cart_blamer_listener::declare();
    authentication_success_listener::declare();
    jwt_audience_listener::declare();
}
