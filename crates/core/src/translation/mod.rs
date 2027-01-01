//! `sylius/sylius src/Sylius/Component/Core/Translation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Translation

pub mod translatable_entity_locale_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    translatable_entity_locale_assigner::declare();
}
