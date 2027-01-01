//! `sylius/resource-bundle src/Bundle/Form/Type`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form/Type

pub mod abstract_resource_type;
pub mod archivable_type;
pub mod default_resource_type;
pub mod fixed_collection_type;
pub mod resource_autocomplete_choice_type;
pub mod resource_to_identifier_type;
pub mod resource_translations_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_resource_type::declare();
    archivable_type::declare();
    default_resource_type::declare();
    fixed_collection_type::declare();
    resource_autocomplete_choice_type::declare();
    resource_to_identifier_type::declare();
    resource_translations_type::declare();
}
