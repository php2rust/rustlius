//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command

pub mod account;
pub mod admin;
pub mod cart;
pub mod catalog;
pub mod checkout;
pub mod customer;
pub mod payment;
pub mod promotion;
pub mod resend_order_confirmation_email;
pub mod resend_shipment_confirmation_email;
pub mod send_contact_request;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    admin::declare();
    cart::declare();
    catalog::declare();
    checkout::declare();
    customer::declare();
    payment::declare();
    promotion::declare();
    resend_order_confirmation_email::declare();
    resend_shipment_confirmation_email::declare();
    send_contact_request::declare();
}
