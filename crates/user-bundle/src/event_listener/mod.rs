//! `sylius/sylius src/Sylius/Bundle/UserBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener

pub mod password_updater_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    password_updater_listener::declare();
}
