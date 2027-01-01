//! `sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Eligibility`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Checker/Eligibility

pub mod zone_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    zone_eligibility_checker::declare();
}
