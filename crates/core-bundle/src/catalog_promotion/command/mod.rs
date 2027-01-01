//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Command

pub mod apply_catalog_promotions_on_variants;
pub mod disable_catalog_promotion;
pub mod remove_catalog_promotion;
pub mod update_catalog_promotion_state;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    apply_catalog_promotions_on_variants::declare();
    disable_catalog_promotion::declare();
    remove_catalog_promotion::declare();
    update_catalog_promotion_state::declare();
}
