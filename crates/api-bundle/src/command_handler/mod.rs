//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler

pub mod account;
pub mod cart;
pub mod catalog;
pub mod checkout;
pub mod customer;
pub mod payment;
pub mod promotion;
pub mod send_contact_request_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    account::declare();
    cart::declare();
    catalog::declare();
    checkout::declare();
    customer::declare();
    payment::declare();
    promotion::declare();
    send_contact_request_handler::declare();
}
