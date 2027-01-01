//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Controller

pub mod order_pay_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_pay_controller::declare();
}
