//! `sylius/resource/Symfony/Validator/EventListener`.
//!
//! Upstream: sylius/resource/Symfony/Validator/EventListener

pub mod validation_exception_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    validation_exception_listener::declare();
}
