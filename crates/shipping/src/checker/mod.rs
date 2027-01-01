//! `sylius/sylius src/Sylius/Component/Shipping/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker

pub mod eligibility;
pub mod rule;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    eligibility::declare();
    rule::declare();
}
