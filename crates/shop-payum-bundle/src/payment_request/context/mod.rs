//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Context`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Context

pub mod payment_request_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_request_context::declare();
}
