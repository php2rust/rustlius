//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/DataTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/DataTransformer

pub mod product_taxon_to_taxon_transformer;
pub mod product_variants_to_codes_transformer;
pub mod products_to_codes_transformer;
pub mod taxons_to_codes_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_taxon_to_taxon_transformer::declare();
    product_variants_to_codes_transformer::declare();
    products_to_codes_transformer::declare();
    taxons_to_codes_transformer::declare();
}
