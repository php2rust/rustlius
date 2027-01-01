//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Payment`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Payment

pub mod add_payment_request;
pub mod update_payment_request;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    add_payment_request::declare();
    update_payment_request::declare();
}
