//! `sylius/sylius src/Sylius/Bundle/ApiBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator

pub mod constraints;
pub mod denormalization_violation_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
    denormalization_violation_factory::declare();
}
