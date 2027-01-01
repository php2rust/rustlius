//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandHandler/Offline`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandHandler/Offline

pub mod capture_payment_request_handler;
pub mod status_payment_request_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    capture_payment_request_handler::declare();
    status_payment_request_handler::declare();
}
