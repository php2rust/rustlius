//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Command

pub mod account;
pub mod admin;
pub mod resend_order_confirmation_email;
pub mod resend_shipment_confirmation_email;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    admin::declare();
    resend_order_confirmation_email::declare();
    resend_shipment_confirmation_email::declare();
}
