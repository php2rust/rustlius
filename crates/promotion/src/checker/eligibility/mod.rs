//! `sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Eligibility

pub mod composite_promotion_coupon_eligibility_checker;
pub mod composite_promotion_eligibility_checker;
pub mod promotion_archival_eligibility_checker;
pub mod promotion_coupon_duration_eligibility_checker;
pub mod promotion_coupon_usage_limit_eligibility_checker;
pub mod promotion_duration_eligibility_checker;
pub mod promotion_rules_eligibility_checker;
pub mod promotion_subject_coupon_eligibility_checker;
pub mod promotion_usage_limit_eligibility_checker;
pub mod without_own_adjustments_promotion_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_promotion_coupon_eligibility_checker::declare();
    composite_promotion_eligibility_checker::declare();
    promotion_archival_eligibility_checker::declare();
    promotion_coupon_duration_eligibility_checker::declare();
    promotion_coupon_usage_limit_eligibility_checker::declare();
    promotion_duration_eligibility_checker::declare();
    promotion_rules_eligibility_checker::declare();
    promotion_subject_coupon_eligibility_checker::declare();
    promotion_usage_limit_eligibility_checker::declare();
    without_own_adjustments_promotion_eligibility_checker::declare();
}
