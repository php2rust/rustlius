//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Canceller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Canceller

pub mod payment_request_canceller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_request_canceller::declare();
}
