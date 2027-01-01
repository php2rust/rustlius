//! `sylius/theme-bundle src/Translation/Provider/Loader`.
//!
//! Upstream: sylius/theme-bundle src/Translation/Provider/Loader

pub mod translator_loader_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    translator_loader_provider::declare();
}
