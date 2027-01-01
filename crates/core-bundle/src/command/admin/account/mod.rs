//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command/Admin/Account

pub mod request_reset_password_email;
pub mod reset_password;
pub mod send_reset_password_email;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_reset_password_email::declare();
    reset_password::declare();
    send_reset_password_email::declare();
}
