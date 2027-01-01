//! `sylius/sylius src/Sylius/Bundle/CurrencyBundle/Doctrine/ORM`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Doctrine/ORM

pub mod currency_repository;
pub mod exchange_rate_repository;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency_repository::declare();
    exchange_rate_repository::declare();
}
