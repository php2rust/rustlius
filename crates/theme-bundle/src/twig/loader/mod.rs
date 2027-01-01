//! `sylius/theme-bundle src/Twig/Loader`.
//!
//! Upstream: sylius/theme-bundle src/Twig/Loader

pub mod themed_template_loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    themed_template_loader::declare();
}
