//! `sylius/sylius src/Sylius/Bundle/MoneyBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Form/Type

pub mod money_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    money_type::declare();
}
