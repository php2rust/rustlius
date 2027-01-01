//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Order

pub mod checker;
pub mod number_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    checker::declare();
    number_generator::declare();
}
