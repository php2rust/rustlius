//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Security`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Security

pub mod order_adjustments_voter;
pub mod shop_user_voter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_adjustments_voter::declare();
    shop_user_voter::declare();
}
