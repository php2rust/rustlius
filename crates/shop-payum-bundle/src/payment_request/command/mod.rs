//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Command

pub mod authorize_payment_request;
pub mod capture_payment_request;
pub mod notify_payment_request;
pub mod status_payment_request;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authorize_payment_request::declare();
    capture_payment_request::declare();
    notify_payment_request::declare();
    status_payment_request::declare();
}
