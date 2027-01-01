//! `sylius/resource/Translation/Provider`.
//!
//! Upstream: sylius/resource/Translation/Provider

pub mod immutable_translation_locale_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    immutable_translation_locale_provider::declare();
}
