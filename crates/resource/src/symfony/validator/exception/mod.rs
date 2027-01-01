//! `sylius/resource/Symfony/Validator/Exception`.
//!
//! Upstream: sylius/resource/Symfony/Validator/Exception

pub mod validation_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    validation_exception::declare();
}
