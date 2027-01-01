//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandProvider/Offline`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/CommandProvider/Offline

pub mod capture_payment_request_command_provider;
pub mod status_payment_request_command_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    capture_payment_request_command_provider::declare();
    status_payment_request_command_provider::declare();
}
