//! `sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Eligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker/Eligibility

pub mod promotion_coupon_per_customer_usage_limit_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    promotion_coupon_per_customer_usage_limit_eligibility_checker::declare();
}
