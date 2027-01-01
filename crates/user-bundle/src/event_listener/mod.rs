//! `sylius/sylius src/Sylius/Bundle/UserBundle/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener

pub mod mailer_listener;
pub mod password_updater_listener;
pub mod user_delete_listener;
pub mod user_last_login_subscriber;
pub mod user_reloader_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    mailer_listener::declare();
    password_updater_listener::declare();
    user_delete_listener::declare();
    user_last_login_subscriber::declare();
    user_reloader_listener::declare();
}
