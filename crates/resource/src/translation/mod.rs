//! `sylius/resource/Translation`.
//!
//! Upstream: sylius/resource/Translation

pub mod provider;
pub mod translatable_entity_locale_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    provider::declare();
    translatable_entity_locale_assigner::declare();
}
