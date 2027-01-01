//! `sylius/theme-bundle src/Twig`.
//!
//! Upstream: sylius/theme-bundle src/Twig

pub mod loader;
pub mod locator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    loader::declare();
    locator::declare();
}
