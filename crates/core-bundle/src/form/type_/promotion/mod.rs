//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion

pub mod action;
pub mod filter;
pub mod rule;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    action::declare();
    filter::declare();
    rule::declare();
}
