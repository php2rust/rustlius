//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Checker

pub mod catalog_promotion_eligibility_checker;
pub mod in_for_product_scope_variant_checker;
pub mod in_for_taxons_scope_variant_checker;
pub mod in_for_variants_scope_variant_checker;
pub mod product_variant_for_catalog_promotion_eligibility;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_eligibility_checker::declare();
    in_for_product_scope_variant_checker::declare();
    in_for_taxons_scope_variant_checker::declare();
    in_for_variants_scope_variant_checker::declare();
    product_variant_for_catalog_promotion_eligibility::declare();
}
