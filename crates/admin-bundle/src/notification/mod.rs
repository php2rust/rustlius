//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Notification`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Notification

pub mod composite_notification_provider;
pub mod hub_notification_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_notification_provider::declare();
    hub_notification_provider::declare();
}
