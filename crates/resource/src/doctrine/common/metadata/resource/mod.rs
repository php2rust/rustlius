//! `sylius/resource/Doctrine/Common/Metadata/Resource`.
//!
//! Upstream: sylius/resource/Doctrine/Common/Metadata/Resource

pub mod factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
}
