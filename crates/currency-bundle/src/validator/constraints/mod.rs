//! `sylius/sylius src/Sylius/Bundle/CurrencyBundle/Validator/Constraints`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Validator/Constraints

pub mod different_source_target_currency;
pub mod different_source_target_currency_validator;
pub mod unique_currency_pair;
pub mod unique_currency_pair_validator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    different_source_target_currency::declare();
    different_source_target_currency_validator::declare();
    unique_currency_pair::declare();
    unique_currency_pair_validator::declare();
}
