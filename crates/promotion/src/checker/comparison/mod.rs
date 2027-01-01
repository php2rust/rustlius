//! `sylius/sylius src/Sylius/Component/Promotion/Checker/Comparison`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker/Comparison

pub mod comparison_operator_matcher;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    comparison_operator_matcher::declare();
}
