//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType/Configuration`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType/Configuration

pub mod date_attribute_configuration_type;
pub mod datetime_attribute_configuration_type;
pub mod select_attribute_choices_collection_type;
pub mod select_attribute_configuration_type;
pub mod select_attribute_value_translations_type;
pub mod text_attribute_configuration_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    date_attribute_configuration_type::declare();
    datetime_attribute_configuration_type::declare();
    select_attribute_choices_collection_type::declare();
    select_attribute_configuration_type::declare();
    select_attribute_value_translations_type::declare();
    text_attribute_configuration_type::declare();
}
