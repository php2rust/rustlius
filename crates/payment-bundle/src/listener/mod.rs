//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Listener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Listener

pub mod entity_encryption_listener;
pub mod gateway_config_encryption_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    entity_encryption_listener::declare();
    gateway_config_encryption_listener::declare();
}
