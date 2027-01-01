//! `sylius/resource/Symfony/Form/Factory`.
//!
//! Upstream: sylius/resource/Symfony/Form/Factory

pub mod form_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    form_factory::declare();
}
