//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Action

pub mod payment_request_pay_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_request_pay_action::declare();
}
