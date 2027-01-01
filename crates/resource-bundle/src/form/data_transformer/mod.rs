//! `sylius/resource-bundle src/Bundle/Form/DataTransformer`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Form/DataTransformer

pub mod collection_to_string_transformer;
pub mod recursive_transformer;
pub mod resource_to_identifier_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    collection_to_string_transformer::declare();
    recursive_transformer::declare();
    resource_to_identifier_transformer::declare();
}
