//! `sylius/resource/Metadata/Resource`.
//!
//! Upstream: sylius/resource/Metadata/Resource

pub mod factory;
pub mod resource_class_list;
pub mod resource_metadata_collection;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
    resource_class_list::declare();
    resource_metadata_collection::declare();
}
