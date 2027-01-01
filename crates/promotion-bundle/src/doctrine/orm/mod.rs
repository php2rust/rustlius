//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Doctrine/ORM

pub mod catalog_promotion_repository;
pub mod promotion_coupon_repository;
pub mod promotion_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_repository::declare();
    promotion_coupon_repository::declare();
    promotion_repository::declare();
}
