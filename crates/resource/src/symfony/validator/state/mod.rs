//! `sylius/resource/Symfony/Validator/State`.
//!
//! Upstream: sylius/resource/Symfony/Validator/State

pub mod validate_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    validate_provider::declare();
}
