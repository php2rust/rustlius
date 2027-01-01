//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator/Constraints

pub mod attribute_type;
pub mod attribute_type_validator;
pub mod valid_attribute_value;
pub mod valid_attribute_value_validator;
pub mod valid_select_attribute_configuration;
pub mod valid_select_attribute_configuration_validator;
pub mod valid_text_attribute_configuration;
pub mod valid_text_attribute_configuration_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute_type::declare();
    attribute_type_validator::declare();
    valid_attribute_value::declare();
    valid_attribute_value_validator::declare();
    valid_select_attribute_configuration::declare();
    valid_select_attribute_configuration_validator::declare();
    valid_text_attribute_configuration::declare();
    valid_text_attribute_configuration_validator::declare();
}
