//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AttributeType

pub mod configuration;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    configuration::declare();
}
