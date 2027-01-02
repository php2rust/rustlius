//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest

pub mod action;
pub mod command;
pub mod command_handler;
pub mod command_provider;
pub mod context;
pub mod factory;
pub mod processor;
pub mod resolver;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    command::declare();
    command_handler::declare();
    command_provider::declare();
    context::declare();
    factory::declare();
    processor::declare();
    resolver::declare();
}
