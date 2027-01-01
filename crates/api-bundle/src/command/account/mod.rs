//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Account

pub mod change_payment_method;
pub mod change_shop_user_password;
pub mod register_shop_user;
pub mod request_reset_password_token;
pub mod request_shop_user_verification;
pub mod reset_password;
pub mod send_account_registration_email;
pub mod send_reset_password_email;
pub mod send_shop_user_verification_email;
pub mod verify_shop_user;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    change_payment_method::declare();
    change_shop_user_password::declare();
    register_shop_user::declare();
    request_reset_password_token::declare();
    request_shop_user_verification::declare();
    reset_password::declare();
    send_account_registration_email::declare();
    send_reset_password_email::declare();
    send_shop_user_verification_email::declare();
    verify_shop_user::declare();
}
