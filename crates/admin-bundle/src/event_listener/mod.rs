//! `sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/EventListener

pub mod admin_filter_subscriber;
pub mod admin_section_cache_control_subscriber;
pub mod locale_listener;
pub mod resource_delete_exception_listener;
pub mod resource_delete_listener;
pub mod shipment_ship_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    admin_filter_subscriber::declare();
    admin_section_cache_control_subscriber::declare();
    locale_listener::declare();
    resource_delete_exception_listener::declare();
    resource_delete_listener::declare();
    shipment_ship_listener::declare();
}
