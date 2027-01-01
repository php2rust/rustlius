//! `sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Promotion

pub mod generate_promotion_coupon_handler;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    generate_promotion_coupon_handler::declare();
}
