//! The models of a theme.
//!
//! Upstream: sylius/theme-bundle src/Model

pub mod theme;
pub mod theme_author;
pub mod theme_screenshot;

/// Registers the classes.
pub(crate) fn declare() {
    theme::declare();
    theme_author::declare();
    theme_screenshot::declare();
}
