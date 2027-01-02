//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type

pub mod attribute_choice_type;
pub mod attribute_translation_type;
pub mod attribute_type;
pub mod attribute_type_choice_type;
pub mod attribute_value_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    attribute_choice_type::declare();
    attribute_translation_type::declare();
    attribute_type::declare();
    attribute_type_choice_type::declare();
    attribute_value_type::declare();
}
