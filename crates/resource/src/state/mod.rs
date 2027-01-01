//! `sylius/resource`.
//!
//! Upstream: sylius/resource

pub mod factory;
pub mod processor;
pub mod provider;
pub mod responder;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
    processor::declare();
    provider::declare();
    responder::declare();
}
