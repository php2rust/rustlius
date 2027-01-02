//! `sylius/sylius src/Sylius/Bundle/PayumBundle/OrderPay/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/OrderPay/Provider

pub mod payum_after_pay_response_provider;
pub mod payum_pay_response_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payum_after_pay_response_provider::declare();
    payum_pay_response_provider::declare();
}
