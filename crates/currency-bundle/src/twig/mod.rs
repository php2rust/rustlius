//! `sylius/sylius src/Sylius/Bundle/CurrencyBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CurrencyBundle/Twig

pub mod currency_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency_extension::declare();
}
