//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Listener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Listener

pub mod catalog_promotion_created_listener;
pub mod catalog_promotion_ended_listener;
pub mod catalog_promotion_state_changed_listener;
pub mod catalog_promotion_updated_listener;
pub mod product_created_listener;
pub mod product_updated_listener;
pub mod product_variant_created_listener;
pub mod product_variant_updated_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_created_listener::declare();
    catalog_promotion_ended_listener::declare();
    catalog_promotion_state_changed_listener::declare();
    catalog_promotion_updated_listener::declare();
    product_created_listener::declare();
    product_updated_listener::declare();
    product_variant_created_listener::declare();
    product_variant_updated_listener::declare();
}
