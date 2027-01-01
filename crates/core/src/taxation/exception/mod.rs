//! `sylius/sylius src/Sylius/Component/Core/Taxation/Exception`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation/Exception

pub mod unsupported_tax_calculation_strategy_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    unsupported_tax_calculation_strategy_exception::declare();
}
