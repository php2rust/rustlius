//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay

pub mod action;
pub mod controller;
pub mod handler;
pub mod processor;
pub mod provider;
pub mod resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    controller::declare();
    handler::declare();
    processor::declare();
    provider::declare();
    resolver::declare();
}
