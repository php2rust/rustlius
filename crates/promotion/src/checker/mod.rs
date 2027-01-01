//! `sylius/sylius src/Sylius/Component/Promotion/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Promotion/Checker

pub mod comparison;
pub mod eligibility;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    comparison::declare();
    eligibility::declare();
}
