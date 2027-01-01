//! `sylius/theme-bundle src/Translation/Resource`.
//!
//! Upstream: sylius/theme-bundle src/Translation/Resource

pub mod theme_translation_resource;
pub mod translation_resource;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    theme_translation_resource::declare();
    translation_resource::declare();
}
