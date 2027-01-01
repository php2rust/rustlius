//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer

pub mod account_registration_email_manager;
pub mod account_verification_email_manager;
pub mod contact_email_manager;
pub mod order_email_manager;
pub mod reset_password_email_manager;
pub mod shipment_email_manager;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account_registration_email_manager::declare();
    account_verification_email_manager::declare();
    contact_email_manager::declare();
    order_email_manager::declare();
    reset_password_email_manager::declare();
    shipment_email_manager::declare();
}
