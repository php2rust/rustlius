//! `sylius/sylius src/Sylius/Component/Core/Provider/ProductVariantMap`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider/ProductVariantMap

pub mod product_variant_applied_promotions_map_provider;
pub mod product_variant_lowest_price_map_provider;
pub mod product_variant_options_map_provider;
pub mod product_variant_original_price_map_provider;
pub mod product_variant_price_map_provider;
pub mod product_variants_map_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    product_variant_applied_promotions_map_provider::declare();
    product_variant_lowest_price_map_provider::declare();
    product_variant_options_map_provider::declare();
    product_variant_original_price_map_provider::declare();
    product_variant_price_map_provider::declare();
    product_variants_map_provider::declare();
}
