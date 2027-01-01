//! `sylius/resource/Factory`.
//!
//! Upstream: sylius/resource/Factory

pub mod factory;
pub mod translatable_factory;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    factory::declare();
    translatable_factory::declare();
}
