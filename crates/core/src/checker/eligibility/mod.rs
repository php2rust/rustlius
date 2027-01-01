//! `sylius/sylius src/Sylius/Component/Core/Checker/Eligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/Eligibility

pub mod promotion_coupon_channel_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_coupon_channel_eligibility_checker::declare();
}
