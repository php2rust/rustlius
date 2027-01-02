//! `sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/CommandProvider

pub mod authorize_command_provider;
pub mod capture_command_provider;
pub mod notify_command_provider;
pub mod payum_actions_command_provider;
pub mod status_command_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    authorize_command_provider::declare();
    capture_command_provider::declare();
    notify_command_provider::declare();
    payum_actions_command_provider::declare();
    status_command_provider::declare();
}
