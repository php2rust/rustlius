//! `sylius/sylius src/Sylius/Component/Core/StateResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/StateResolver

pub mod checkout_state_resolver;
pub mod order_payment_state_resolver;
pub mod order_shipping_state_resolver;
pub mod order_state_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checkout_state_resolver::declare();
    order_payment_state_resolver::declare();
    order_shipping_state_resolver::declare();
    order_state_resolver::declare();
}
