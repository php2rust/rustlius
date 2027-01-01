//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Exception

pub mod payment_request_not_supported_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_request_not_supported_exception::declare();
}
