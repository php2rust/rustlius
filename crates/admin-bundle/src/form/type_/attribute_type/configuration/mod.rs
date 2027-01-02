//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AttributeType/Configuration`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AttributeType/Configuration

pub mod select_attribute_choices_collection_type;
pub mod select_attribute_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    select_attribute_choices_collection_type::declare();
    select_attribute_configuration_type::declare();
}
