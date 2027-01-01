//! `sylius/sylius src/Sylius/Component/Core/Payment/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/Provider

pub mod order_payment_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_payment_provider::declare();
}
