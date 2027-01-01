//! `sylius/sylius src/Sylius/Component/Core/Shipping/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Shipping/Calculator

pub mod flat_rate_calculator;
pub mod per_unit_rate_calculator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    flat_rate_calculator::declare();
    per_unit_rate_calculator::declare();
}
