//! `sylius/sylius src/Sylius/Component/Core/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Provider

pub mod channel_based_locale_provider;
pub mod translation_locale_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_based_locale_provider::declare();
    translation_locale_provider::declare();
}
