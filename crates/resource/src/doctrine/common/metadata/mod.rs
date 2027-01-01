//! `sylius/resource/Doctrine/Common/Metadata`.
//!
//! Upstream: sylius/resource/Doctrine/Common/Metadata

pub mod resource;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    resource::declare();
}
