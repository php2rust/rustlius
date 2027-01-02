//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Action`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Action

pub mod payment_method_notify_action;
pub mod payment_request_notify_action;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payment_method_notify_action::declare();
    payment_request_notify_action::declare();
}
