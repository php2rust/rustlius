//! `sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator

pub mod constraints;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
}
