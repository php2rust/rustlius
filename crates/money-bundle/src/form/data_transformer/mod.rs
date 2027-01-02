//! `sylius/sylius src/Sylius/Bundle/MoneyBundle/Form/DataTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/MoneyBundle/Form/DataTransformer

pub mod sylius_money_transformer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    sylius_money_transformer::declare();
}
