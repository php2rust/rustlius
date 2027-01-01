//! `sylius/resource/Metadata/Mutator`.
//!
//! Upstream: sylius/resource/Metadata/Mutator

pub mod operation_mutator_collection;
pub mod resource_mutator_collection;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    operation_mutator_collection::declare();
    resource_mutator_collection::declare();
}
