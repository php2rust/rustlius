//! `sylius/theme-bundle src/Translation/Provider`.
//!
//! Upstream: sylius/theme-bundle src/Translation/Provider

pub mod loader;
pub mod resource;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    loader::declare();
    resource::declare();
}
