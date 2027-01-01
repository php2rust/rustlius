//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Checker

pub mod applied_coupon_eligibility_checker;
pub mod order_payment_request_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    applied_coupon_eligibility_checker::declare();
    order_payment_request_eligibility_checker::declare();
}
