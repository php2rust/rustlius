//! `sylius/sylius src/Sylius/Bundle/UserBundle/Form/Model`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/Model

pub mod change_password;
pub mod password_reset;
pub mod password_reset_request;

/// Registers the classes.
pub(crate) fn declare() {
    change_password::declare();
    password_reset::declare();
    password_reset_request::declare();
}
