//! `sylius/sylius src/Sylius/Bundle/MoneyBundle/Formatter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Formatter

pub mod money_formatter;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    money_formatter::declare();
}
