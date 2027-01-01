//! `sylius/sylius src/Sylius/Component/Shipping/Checker/Eligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker/Eligibility

pub mod category_requirement_eligibility_checker;
pub mod composite_shipping_method_eligibility_checker;
pub mod shipping_method_rules_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    category_requirement_eligibility_checker::declare();
    composite_shipping_method_eligibility_checker::declare();
    shipping_method_rules_eligibility_checker::declare();
}
