//! `sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Validator

pub mod constraints;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    constraints::declare();
}
