//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Normalizer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Normalizer

pub mod symfony_request_normalizer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    symfony_request_normalizer::declare();
}
