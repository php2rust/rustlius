//! `sylius/sylius src/Sylius/Bundle/UserBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/Type

pub mod user_change_password_type;
pub mod user_login_type;
pub mod user_request_password_reset_type;
pub mod user_reset_password_type;
pub mod user_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user_change_password_type::declare();
    user_login_type::declare();
    user_request_password_reset_type::declare();
    user_reset_password_type::declare();
    user_type::declare();
}
