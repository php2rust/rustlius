//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account

pub mod change_payment_method_handler;
pub mod change_shop_user_password_handler;
pub mod register_shop_user_handler;
pub mod request_reset_password_token_handler;
pub mod request_shop_user_verification_handler;
pub mod reset_password_handler;
pub mod send_account_registration_email_handler;
pub mod send_reset_password_email_handler;
pub mod send_shop_user_verification_email_handler;
pub mod verify_shop_user_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    change_payment_method_handler::declare();
    change_shop_user_password_handler::declare();
    register_shop_user_handler::declare();
    request_reset_password_token_handler::declare();
    request_shop_user_verification_handler::declare();
    reset_password_handler::declare();
    send_account_registration_email_handler::declare();
    send_reset_password_email_handler::declare();
    send_shop_user_verification_email_handler::declare();
    verify_shop_user_handler::declare();
}
