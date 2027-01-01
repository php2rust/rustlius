//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Provider

pub mod eligible_catalog_promotions_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    eligible_catalog_promotions_provider::declare();
}
