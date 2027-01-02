//! `sylius/sylius src/Sylius/Bundle/ProductBundle/Form/DataTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/DataTransformer

pub mod product_variant_to_product_options_transformer;
pub mod products_to_product_associations_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_variant_to_product_options_transformer::declare();
    products_to_product_associations_transformer::declare();
}
