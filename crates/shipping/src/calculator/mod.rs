//! `sylius/sylius src/Sylius/Component/Shipping/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Calculator

pub mod delegating_calculator;
pub mod flat_rate_calculator;
pub mod per_unit_rate_calculator;
pub mod undefined_shipping_method_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    delegating_calculator::declare();
    flat_rate_calculator::declare();
    per_unit_rate_calculator::declare();
    undefined_shipping_method_exception::declare();
}
