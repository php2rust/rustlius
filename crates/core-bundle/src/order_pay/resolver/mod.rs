//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Resolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Resolver

pub mod payment_to_pay_resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_to_pay_resolver::declare();
}
