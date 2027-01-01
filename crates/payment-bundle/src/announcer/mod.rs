//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Announcer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Announcer

pub mod payment_request_announcer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_request_announcer::declare();
}
