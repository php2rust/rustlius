//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Processor

pub mod all_product_variants_catalog_promotions_processor;
pub mod catalog_promotion_clearer;
pub mod catalog_promotion_removal_processor;
pub mod catalog_promotion_state_processor;
pub mod product_catalog_promotions_processor;
pub mod product_variant_catalog_promotions_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    all_product_variants_catalog_promotions_processor::declare();
    catalog_promotion_clearer::declare();
    catalog_promotion_removal_processor::declare();
    catalog_promotion_state_processor::declare();
    product_catalog_promotions_processor::declare();
    product_variant_catalog_promotions_processor::declare();
}
