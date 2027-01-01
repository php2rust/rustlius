//! `sylius/resource/Symfony/Form/State`.
//!
//! Upstream: sylius/resource/Symfony/Form/State

pub mod form_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form_provider::declare();
}
