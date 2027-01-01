//! `sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Calculator

pub mod catalog_promotion_price_calculator;
pub mod fixed_discount_price_calculator;
pub mod percentage_discount_price_calculator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    catalog_promotion_price_calculator::declare();
    fixed_discount_price_calculator::declare();
    percentage_discount_price_calculator::declare();
}
