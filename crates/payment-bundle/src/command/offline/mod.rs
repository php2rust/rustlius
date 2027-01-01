//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Command/Offline`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Command/Offline

pub mod capture_payment_request;
pub mod status_payment_request;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    capture_payment_request::declare();
    status_payment_request::declare();
}
