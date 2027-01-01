//! `sylius/sylius src/Sylius/Component/Attribute/AttributeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Attribute/AttributeType

pub mod checkbox_attribute_type;
pub mod date_attribute_type;
pub mod datetime_attribute_type;
pub mod float_attribute_type;
pub mod integer_attribute_type;
pub mod percent_attribute_type;
pub mod select_attribute_type;
pub mod text_attribute_type;
pub mod textarea_attribute_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checkbox_attribute_type::declare();
    date_attribute_type::declare();
    datetime_attribute_type::declare();
    float_attribute_type::declare();
    integer_attribute_type::declare();
    percent_attribute_type::declare();
    select_attribute_type::declare();
    text_attribute_type::declare();
    textarea_attribute_type::declare();
}
