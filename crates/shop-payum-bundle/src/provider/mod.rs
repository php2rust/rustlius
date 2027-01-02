//! `sylius/sylius src/Sylius/Bundle/PayumBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Provider

pub mod payment_description_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_description_provider::declare();
}
