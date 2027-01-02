//! `sylius/theme-bundle src/Asset/Installer`.
//!
//! Upstream: sylius/theme-bundle src/Asset/Installer

pub mod assets_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    assets_provider::declare();
}
