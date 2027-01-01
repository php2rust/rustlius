//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandProvider

pub mod abstract_service_command_provider;
pub mod actions_command_provider;
pub mod gateway_factory_command_provider;
pub mod offline;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_service_command_provider::declare();
    actions_command_provider::declare();
    gateway_factory_command_provider::declare();
    offline::declare();
}
