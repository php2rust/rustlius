//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Applicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Applicator

pub mod action_based_discount_applicator;
pub mod catalog_promotion_applicator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action_based_discount_applicator::declare();
    catalog_promotion_applicator::declare();
}
