//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Taxation/Strategy`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Taxation/Strategy

pub mod tax_calculation_strategy;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    tax_calculation_strategy::declare();
}
