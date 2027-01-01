//! `sylius/sylius src/Sylius/Component/Taxation/Checker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxation/Checker

pub mod tax_rate_date_eligibility_checker;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    tax_rate_date_eligibility_checker::declare();
}
