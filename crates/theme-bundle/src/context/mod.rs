//! `sylius/theme-bundle src/Context`.
//!
//! Upstream: sylius/theme-bundle src/Context

pub mod empty_theme_context;
pub mod settable_theme_context;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    empty_theme_context::declare();
    settable_theme_context::declare();
}
