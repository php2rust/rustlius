//! `sylius/sylius src/Sylius/Bundle/ShopBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller

pub mod contact_controller;
pub mod currency_switch_controller;
pub mod locale_switch_controller;
pub mod redirect;
pub mod redirect_trait;
pub mod registration_thank_you_controller;
pub mod resend_verification_email_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    contact_controller::declare();
    currency_switch_controller::declare();
    locale_switch_controller::declare();
    registration_thank_you_controller::declare();
    resend_verification_email_controller::declare();
}
