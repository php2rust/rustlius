//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Announcer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Announcer

pub mod catalog_promotion_announcer;
pub mod catalog_promotion_removal_announcer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_announcer::declare();
    catalog_promotion_removal_announcer::declare();
}
