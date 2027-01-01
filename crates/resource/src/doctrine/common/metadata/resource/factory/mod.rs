//! `sylius/resource/Doctrine/Common/Metadata/Resource/Factory`.
//!
//! Upstream: sylius/resource/Doctrine/Common/Metadata/Resource/Factory

pub mod doctrine_resource_metadata_collection_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    doctrine_resource_metadata_collection_factory::declare();
}
