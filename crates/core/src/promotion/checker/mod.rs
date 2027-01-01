//! `sylius/sylius src/Sylius/Component/Core/Promotion/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Checker

pub mod eligibility;
pub mod product_in_promotion_rule_checker;
pub mod rule;
pub mod taxon_in_promotion_rule_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    eligibility::declare();
    product_in_promotion_rule_checker::declare();
    rule::declare();
    taxon_in_promotion_rule_checker::declare();
}
