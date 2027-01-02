//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Shipping

pub mod calculator;
pub mod rule;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    calculator::declare();
    rule::declare();
}
