//! `sylius/sylius src/Sylius/Component/Core/Promotion/Applicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Promotion/Applicator

pub mod units_promotion_adjustments_applicator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    units_promotion_adjustments_applicator::declare();
}
