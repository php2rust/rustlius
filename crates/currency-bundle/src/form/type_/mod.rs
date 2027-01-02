//! `sylius/sylius src/Sylius/Bundle/CurrencyBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Form/Type

pub mod currency_choice_type;
pub mod currency_type;
pub mod exchange_rate_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency_choice_type::declare();
    currency_type::declare();
    exchange_rate_type::declare();
}
