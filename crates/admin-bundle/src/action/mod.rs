//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action

pub mod account;
pub mod remove_avatar_action;
pub mod resend_order_confirmation_email_action;
pub mod resend_shipment_confirmation_email_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    remove_avatar_action::declare();
    resend_order_confirmation_email_action::declare();
    resend_shipment_confirmation_email_action::declare();
}
