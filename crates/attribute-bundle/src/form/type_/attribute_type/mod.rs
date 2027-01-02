//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type

#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
pub mod attribute_type;
pub mod checkbox_attribute_type;
pub mod configuration;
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
    attribute_type::declare();
    checkbox_attribute_type::declare();
    configuration::declare();
    date_attribute_type::declare();
    datetime_attribute_type::declare();
    float_attribute_type::declare();
    integer_attribute_type::declare();
    percent_attribute_type::declare();
    select_attribute_type::declare();
    text_attribute_type::declare();
    textarea_attribute_type::declare();
}
