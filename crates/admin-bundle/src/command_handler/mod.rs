//! `sylius/sylius src/Sylius/Bundle/AdminBundle/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/CommandHandler

pub mod create_admin_user_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    create_admin_user_handler::declare();
}
