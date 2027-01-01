//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/CommandHandler

pub mod apply_catalog_promotions_on_variants_handler;
pub mod disable_catalog_promotion_handler;
pub mod remove_catalog_promotion_handler;
pub mod update_catalog_promotion_state_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    apply_catalog_promotions_on_variants_handler::declare();
    disable_catalog_promotion_handler::declare();
    remove_catalog_promotion_handler::declare();
    update_catalog_promotion_state_handler::declare();
}
