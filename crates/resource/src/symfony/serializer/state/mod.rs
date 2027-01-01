//! `sylius/resource/Symfony/Serializer/State`.
//!
//! Upstream: sylius/resource/Symfony/Serializer/State

pub mod deserialize_provider;
pub mod serialize_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    deserialize_provider::declare();
    serialize_processor::declare();
}
