//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Payment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Payment

pub mod add_payment_request_handler;
pub mod update_payment_request_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_payment_request_handler::declare();
    update_payment_request_handler::declare();
}
