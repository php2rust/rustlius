//! `sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Rule`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Rule

pub mod order_total_greater_than_or_equal_rule_checker;
pub mod order_total_less_than_or_equal_rule_checker;
pub mod order_total_rule_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    order_total_rule_checker::declare();
    order_total_greater_than_or_equal_rule_checker::declare();
    order_total_less_than_or_equal_rule_checker::declare();
}
