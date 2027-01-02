//! `sylius/sylius src/Sylius/Bundle/PayumBundle/OrderPay`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/OrderPay

pub mod provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    provider::declare();
}
