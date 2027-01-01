//! `sylius/sylius src/Sylius/Component/Shipping/Checker/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker/Rule

pub mod total_weight_greater_than_or_equal_rule_checker;
pub mod total_weight_less_than_or_equal_rule_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    total_weight_greater_than_or_equal_rule_checker::declare();
    total_weight_less_than_or_equal_rule_checker::declare();
}
