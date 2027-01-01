//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/EventListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/EventListener

pub mod catalog_promotion_event_listener;
pub mod product_event_listener;
pub mod product_variant_event_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_event_listener::declare();
    product_event_listener::declare();
    product_variant_event_listener::declare();
}
