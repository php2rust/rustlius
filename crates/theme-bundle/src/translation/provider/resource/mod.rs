//! `sylius/theme-bundle src/Translation/Provider/Resource`.
//!
//! Upstream: sylius/theme-bundle src/Translation/Provider/Resource

pub mod composite_translator_resource_provider;
pub mod symfony_translator_resource_provider;
pub mod theme_translator_resource_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    composite_translator_resource_provider::declare();
    symfony_translator_resource_provider::declare();
    theme_translator_resource_provider::declare();
}
