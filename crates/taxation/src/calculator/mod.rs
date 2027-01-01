//! `sylius/sylius src/Sylius/Component/Taxation/Calculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Calculator

pub mod decimal_calculator;
pub mod default_calculator;
pub mod delegating_calculator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    decimal_calculator::declare();
    default_calculator::declare();
    delegating_calculator::declare();
}
