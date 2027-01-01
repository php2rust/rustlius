//! `sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener

pub mod canonicalizer_listener;
pub mod default_username_orm_listener;
pub mod images_remove_listener;
pub mod password_updater_listener;
pub mod product_option_value_deletion_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    canonicalizer_listener::declare();
    default_username_orm_listener::declare();
    images_remove_listener::declare();
    password_updater_listener::declare();
    product_option_value_deletion_listener::declare();
}
