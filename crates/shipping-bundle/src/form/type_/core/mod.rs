//! `sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Core`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/Core

pub mod abstract_configuration_collection_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_configuration_collection_type::declare();
}
