//! `stof/doctrine-extensions-bundle src/Tool`.
//!
//! Upstream: stof/doctrine-extensions-bundle src/Tool

pub mod request_stack_ip_address_provider;
pub mod token_storage_actor_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    request_stack_ip_address_provider::declare();
    token_storage_actor_provider::declare();
}
