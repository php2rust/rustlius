//! `sylius/theme-bundle src/Translation`.
//!
//! Upstream: sylius/theme-bundle src/Translation

pub mod finder;
pub mod provider;
pub mod resource;
pub mod theme_aware_translator;
pub mod translator;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    finder::declare();
    provider::declare();
    resource::declare();
}
