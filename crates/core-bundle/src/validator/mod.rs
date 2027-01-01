//! `sylius/sylius src/Sylius/Bundle/CoreBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator

pub mod constraints;
pub mod initializer;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
    initializer::declare();
}
