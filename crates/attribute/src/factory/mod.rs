//! `sylius/sylius src/Sylius/Component/Attribute/Factory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/Factory

pub mod attribute_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute_factory::declare();
}
