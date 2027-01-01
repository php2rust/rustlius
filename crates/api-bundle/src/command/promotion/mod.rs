//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Promotion

pub mod generate_promotion_coupon;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    generate_promotion_coupon::declare();
}
