//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Factory

pub mod payum_token_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payum_token_factory::declare();
}
