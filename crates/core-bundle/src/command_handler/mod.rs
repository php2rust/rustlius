//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CommandHandler

pub mod account;
pub mod admin;
pub mod resend_order_confirmation_email_handler;
pub mod resend_shipment_confirmation_email_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    admin::declare();
    resend_order_confirmation_email_handler::declare();
    resend_shipment_confirmation_email_handler::declare();
}
