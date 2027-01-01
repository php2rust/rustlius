//! `sylius/sylius src/Sylius/Component/Locale/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Locale/Provider

pub mod cached_locale_collection_provider;
pub mod locale_collection_provider;
pub mod locale_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    cached_locale_collection_provider::declare();
    locale_collection_provider::declare();
    locale_provider::declare();
}
