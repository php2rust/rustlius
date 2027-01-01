//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Admin/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler/Admin/Account

pub mod request_reset_password_email_handler;
pub mod reset_password_handler;
pub mod send_reset_password_email_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_reset_password_email_handler::declare();
    reset_password_handler::declare();
    send_reset_password_email_handler::declare();
}
