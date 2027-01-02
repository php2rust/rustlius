//! `sylius/sylius src/Sylius/Bundle/PromotionBundle/Controller`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Controller

pub mod promotion_coupon_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_coupon_controller::declare();
}
