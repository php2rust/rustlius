//! `sylius/sylius src/Sylius/Bundle/CurrencyBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Validator

pub mod constraints;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
}
