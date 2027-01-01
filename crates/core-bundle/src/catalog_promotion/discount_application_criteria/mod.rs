//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/DiscountApplicationCriteria`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/DiscountApplicationCriteria

pub mod exclusive_criteria;
pub mod minimum_price_criteria;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    exclusive_criteria::declare();
    minimum_price_criteria::declare();
}
