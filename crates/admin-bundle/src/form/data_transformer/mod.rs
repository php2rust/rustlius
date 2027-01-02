//! `sylius/sylius src/Sylius/Bundle/AdminBundle/Form/DataTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/DataTransformer

pub mod products_to_product_associations_transformer;
pub mod resource_to_identifier_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    products_to_product_associations_transformer::declare();
    resource_to_identifier_transformer::declare();
}
