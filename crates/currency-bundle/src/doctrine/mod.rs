//! `sylius/sylius src/Sylius/Bundle/CurrencyBundle/Doctrine`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Doctrine

pub mod orm;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    orm::declare();
}
