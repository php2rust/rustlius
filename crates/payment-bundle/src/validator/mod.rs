//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Validator

pub mod constraints;
pub mod groups_generator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
    groups_generator::declare();
}
