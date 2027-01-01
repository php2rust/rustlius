//! `sylius/sylius src/Sylius/Bundle/MoneyBundle/Twig`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Twig

pub mod convert_money_extension;
pub mod format_money_extension;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    convert_money_extension::declare();
    format_money_extension::declare();
}
